use database::{
    DatabaseConnection, DatabaseConnectionConfig, combine_migrators, migrator_with_table,
    provision_tenant_schema,
};
use integration_test_support::messaging::message_metadata;
use messaging::MessageHandler;
use organization_contracts::v1::OrganizationEvent;
use product_api::adapters::api::AppState;
use product_api::adapters::consumer::OrganizationEventHandler;
use product_api::config::ProductAppConfig;
use product_api::domain::{
    OrganizationId, ProductId, SupplierId, SupplierProduct, SupplierProductId,
    SupplierProductRepository,
};
use product_api::infrastructure::PostgresSupplierProductRepository;
use sqlx::PgPool;
use std::error::Error;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tsid::TSID;

struct TestTenant {
    db: DatabaseConnection,
    slug: String,
    schema: String,
}

impl TestTenant {
    async fn create(
        database_config: &DatabaseConnectionConfig,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let db = DatabaseConnection::connect_with_config(database_config).await?;

        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let slug = format!("product-api-{}-{timestamp}-it", std::process::id());
        let schema = format!("tenant_{}", slug.replace('-', "_"));
        let create_schema = format!("CREATE SCHEMA \"{schema}\"");
        sqlx::raw_sql(sqlx::AssertSqlSafe(create_schema))
            .execute(db.pool())
            .await?;

        let organization_migrations = migrator_with_table(
            combine_migrators([
                shared::database::migrator(),
                sqlx::migrate!("../organization-api/migrations"),
            ]),
            "product_api_it_organization_migrations",
        );
        run_migrations_in_schema(db.pool(), &schema, &organization_migrations).await?;

        let product_migrations = migrator_with_table(
            combine_migrators([shared::database::migrator(), sqlx::migrate!("./migrations")]),
            "product_api_it_migrations",
        );
        let provisioned_schema =
            provision_tenant_schema(db.pool(), &slug, &product_migrations).await?;
        assert_eq!(provisioned_schema, schema);

        Ok(Self { db, slug, schema })
    }

    async fn cleanup(&self) -> Result<(), sqlx::Error> {
        let drop_schema = format!("DROP SCHEMA IF EXISTS \"{}\" CASCADE", self.schema);
        sqlx::raw_sql(sqlx::AssertSqlSafe(drop_schema))
            .execute(self.db.pool())
            .await?;
        sqlx::query("DELETE FROM public.tenants WHERE slug = $1")
            .bind(&self.slug)
            .execute(self.db.pool())
            .await?;
        Ok(())
    }
}

async fn run_migrations_in_schema(
    pool: &PgPool,
    schema: &str,
    migrator: &sqlx::migrate::Migrator,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut connection = pool.acquire().await?;
    sqlx::query("SELECT set_config('search_path', $1, false)")
        .bind(format!("\"{schema}\""))
        .execute(&mut *connection)
        .await?;
    let migration_result = migrator.run(&mut *connection).await;
    let reset_result = sqlx::query("RESET search_path")
        .execute(&mut *connection)
        .await;
    if let Err(error) = reset_result {
        connection.close().await?;
        return Err(Box::new(error));
    }
    migration_result?;
    Ok(())
}

#[tokio::test]
async fn delete_organization_event_only_deletes_products_in_its_tenant_and_organization() {
    let config = config::Config::builder()
        .add_source(
            config::File::with_name(concat!(env!("CARGO_MANIFEST_DIR"), "/cfg/default"))
                .required(false),
        )
        .add_source(config::Environment::with_prefix("APP").separator("__"))
        .build()
        .expect("failed to build product-api test configuration")
        .try_deserialize::<ProductAppConfig>()
        .expect("failed to load product-api test configuration");
    let fixture = TestTenant::create(&config.database)
        .await
        .expect("failed to prepare PostgreSQL integration schema");

    let organization_id = TSID::from(8_765_432u64);
    let other_organization_id = TSID::from(8_765_433u64);
    let organization_id_db = organization_id.number() as i64;
    let other_organization_id_db = other_organization_id.number() as i64;
    let organization_id_string = organization_id.to_string();

    let seed_result = async {
        let insert_organization = format!(
            "INSERT INTO \"{}\".organizations \
             (id, name, document_value, document_type, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6)",
            fixture.schema
        );
        for (id, name, document) in [
            (
                organization_id_db,
                "Integration test organization",
                "integration-test-document",
            ),
            (
                other_organization_id_db,
                "Unrelated integration test organization",
                "unrelated-integration-test-document",
            ),
        ] {
            sqlx::query(sqlx::AssertSqlSafe(insert_organization.as_str()))
                .bind(id)
                .bind(name)
                .bind(document)
                .bind("test")
                .bind("integration-test")
                .bind("integration-test")
                .execute(fixture.db.pool())
                .await?;
        }

        let insert_product = format!(
            "INSERT INTO \"{}\".products \
             (id, organization_id, name, description, sku, price, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            fixture.schema
        );
        for index in 0..25u64 {
            sqlx::query(sqlx::AssertSqlSafe(insert_product.as_str()))
                .bind(TSID::from(9_000_000 + index).number() as i64)
                .bind(organization_id_db)
                .bind(format!("Target product {index}"))
                .bind("Integration test product")
                .bind(format!("TARGET-{index}"))
                .bind(10.0_f64)
                .bind("integration-test")
                .bind("integration-test")
                .execute(fixture.db.pool())
                .await?;
        }
        sqlx::query(sqlx::AssertSqlSafe(insert_product.as_str()))
            .bind(TSID::from(9_000_100u64).number() as i64)
            .bind(other_organization_id_db)
            .bind("Unrelated product")
            .bind("Unrelated integration test product")
            .bind("UNRELATED-001")
            .bind(20.0_f64)
            .bind("integration-test")
            .bind("integration-test")
            .execute(fixture.db.pool())
            .await?;
        Ok::<(), sqlx::Error>(())
    }
    .await;

    let handler_result = if seed_result.is_ok() {
        let handler =
            OrganizationEventHandler::new(AppState::new(Arc::new(config), fixture.db.clone()));
        handler
            .handle(
                OrganizationEvent::delete(organization_id_string),
                message_metadata(
                    "OrganizationEvent",
                    100,
                    Some("organization-delete-it"),
                    Some("organization-api"),
                    Some(&fixture.slug),
                ),
            )
            .await
    } else {
        Ok(())
    };

    let target_rows_query = format!(
        "SELECT deleted, updated_by FROM \"{}\".products \
         WHERE organization_id = $1 ORDER BY id",
        fixture.schema
    );
    let target_rows =
        sqlx::query_as::<_, (bool, String)>(sqlx::AssertSqlSafe(target_rows_query.as_str()))
            .bind(organization_id_db)
            .fetch_all(fixture.db.pool())
            .await;
    let unrelated_rows_query = format!(
        "SELECT deleted FROM \"{}\".products WHERE organization_id = $1",
        fixture.schema
    );
    let unrelated_rows =
        sqlx::query_scalar::<_, bool>(sqlx::AssertSqlSafe(unrelated_rows_query.as_str()))
            .bind(other_organization_id_db)
            .fetch_all(fixture.db.pool())
            .await;

    fixture
        .cleanup()
        .await
        .expect("failed to clean up PostgreSQL integration schema");

    seed_result.expect("failed to seed PostgreSQL integration schema");
    assert!(
        handler_result.is_ok(),
        "handler failed: {}",
        handler_result.unwrap_err().message
    );
    let target_rows = target_rows.expect("failed to query target products");
    let unrelated_rows = unrelated_rows.expect("failed to query unrelated products");

    assert_eq!(target_rows.len(), 25);
    assert!(
        target_rows
            .iter()
            .all(|(deleted, updated_by)| *deleted && updated_by == "organization-api")
    );
    assert_eq!(unrelated_rows, vec![false]);
}

#[tokio::test]
async fn supplier_product_repository_upserts_records_with_optional_organization() {
    let config = config::Config::builder()
        .add_source(
            config::File::with_name(concat!(env!("CARGO_MANIFEST_DIR"), "/cfg/default"))
                .required(false),
        )
        .add_source(config::Environment::with_prefix("APP").separator("__"))
        .build()
        .expect("failed to build product-api test configuration")
        .try_deserialize::<ProductAppConfig>()
        .expect("failed to load product-api test configuration");
    let fixture = TestTenant::create(&config.database)
        .await
        .expect("failed to prepare PostgreSQL integration schema");

    let organization_id = TSID::from(8_765_432u64);
    let product_id = TSID::from(9_000_000u64);
    let supplier_id = SupplierId::new(TSID::from(9_200_000u64));
    let other_supplier_id = SupplierId::new(TSID::from(9_200_001u64));
    let seed_result = async {
        let insert_organization = format!(
            "INSERT INTO \"{}\".organizations \
             (id, name, document_value, document_type, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5, $6)",
            fixture.schema
        );
        sqlx::query(sqlx::AssertSqlSafe(insert_organization.as_str()))
            .bind(organization_id.number() as i64)
            .bind("Supplier product test organization")
            .bind("supplier-product-test-document")
            .bind("test")
            .bind("integration-test")
            .bind("integration-test")
            .execute(fixture.db.pool())
            .await?;

        let insert_product = format!(
            "INSERT INTO \"{}\".products \
             (id, organization_id, name, created_by, updated_by) \
             VALUES ($1, $2, $3, $4, $5)",
            fixture.schema
        );
        sqlx::query(sqlx::AssertSqlSafe(insert_product.as_str()))
            .bind(product_id.number() as i64)
            .bind(organization_id.number() as i64)
            .bind("Supplier product test product")
            .bind("integration-test")
            .bind("integration-test")
            .execute(fixture.db.pool())
            .await?;

        let mut connection = fixture.db.pool().acquire().await?;
        sqlx::query("SELECT set_config('search_path', $1, false)")
            .bind(format!("\"{}\"", fixture.schema))
            .execute(&mut *connection)
            .await?;

        let repository = PostgresSupplierProductRepository::new();
        let first = repository
            .save_or_update(
                &mut connection,
                &SupplierProduct::new(
                    SupplierProductId::new(TSID::from(9_100_000u64)),
                    supplier_id,
                    ProductId::new(product_id),
                    None,
                    Some("UNSCOPED-SKU".to_owned()),
                    Some(15.0),
                ),
            )
            .await
            .expect("unscoped supplier product should be inserted");
        let updated = repository
            .save_or_update(
                &mut connection,
                &SupplierProduct::new(
                    SupplierProductId::new(TSID::from(9_100_001u64)),
                    supplier_id,
                    ProductId::new(product_id),
                    None,
                    Some("UPDATED-UNSCOPED-SKU".to_owned()),
                    Some(17.5),
                ),
            )
            .await
            .expect("unscoped supplier product should be updated");
        let organization_scoped = repository
            .save_or_update(
                &mut connection,
                &SupplierProduct::new(
                    SupplierProductId::new(TSID::from(9_100_002u64)),
                    supplier_id,
                    ProductId::new(product_id),
                    Some(OrganizationId::new(organization_id)),
                    Some("SCOPED-SKU".to_owned()),
                    Some(20.0),
                ),
            )
            .await
            .expect("organization-scoped supplier product should be inserted");
        let other_supplier_product = repository
            .save_or_update(
                &mut connection,
                &SupplierProduct::new(
                    SupplierProductId::new(TSID::from(9_100_003u64)),
                    other_supplier_id,
                    ProductId::new(product_id),
                    Some(OrganizationId::new(organization_id)),
                    Some("OTHER-SUPPLIER-SKU".to_owned()),
                    Some(25.0),
                ),
            )
            .await
            .expect("another supplier product should be inserted separately");

        assert_eq!(updated.id(), first.id());
        assert_eq!(updated.supplier_id(), supplier_id);
        assert_eq!(updated.organization_id(), None);
        assert_eq!(updated.sku(), Some("UPDATED-UNSCOPED-SKU"));
        assert_eq!(updated.price(), Some(17.5));
        assert_eq!(
            organization_scoped.organization_id(),
            Some(OrganizationId::new(organization_id))
        );
        assert_eq!(other_supplier_product.supplier_id(), other_supplier_id);
        assert_ne!(other_supplier_product.id(), organization_scoped.id());

        sqlx::query("RESET search_path")
            .execute(&mut *connection)
            .await?;
        Ok::<(), sqlx::Error>(())
    }
    .await;

    let cleanup_result = fixture.cleanup().await;
    seed_result.expect("failed to exercise supplier product PostgreSQL upsert");
    cleanup_result.expect("failed to clean up PostgreSQL integration schema");
}
