use crate::domain::{
    OrganizationId, SupplierProduct, SupplierProductId, SupplierProductRepository,
};
use crate::errors::ProductBusinessErrors;
use async_trait::async_trait;
use shared::entities::BusinessError;
use sqlx::PgConnection;
use tracing::error;
use tsid::TSID;

#[derive(sqlx::FromRow)]
struct SupplierProductRow {
    id: i64,
    product_id: i64,
    organization_id: i64,
    sku: Option<String>,
    price: Option<f64>,
}

impl From<SupplierProductRow> for SupplierProduct {
    fn from(row: SupplierProductRow) -> Self {
        Self::new(
            SupplierProductId::new(TSID::from(row.id as u64)),
            crate::domain::ProductId::new(TSID::from(row.product_id as u64)),
            OrganizationId::new(TSID::from(row.organization_id as u64)),
            row.sku,
            row.price,
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct PostgresSupplierProductRepository;

impl PostgresSupplierProductRepository {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl SupplierProductRepository for PostgresSupplierProductRepository {
    async fn find_active_organization_ids(
        &self,
        conn: &mut PgConnection,
    ) -> Result<Vec<OrganizationId>, BusinessError> {
        let ids = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM organizations WHERE deleted = FALSE ORDER BY id",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(|err| {
            error!("Failed to list active organizations for supplier products: {err:?}");
            ProductBusinessErrors::query_failed(err)
        })?;

        Ok(ids
            .into_iter()
            .map(|id| OrganizationId::new(TSID::from(id as u64)))
            .collect())
    }

    async fn save_if_absent(
        &self,
        conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError> {
        let row = sqlx::query_as::<_, SupplierProductRow>(
            r#"
                INSERT INTO supplier_products (id, product_id, organization_id, sku, price)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (product_id, organization_id) DO NOTHING
                RETURNING id, product_id, organization_id, sku,
                          price::DOUBLE PRECISION AS price
            "#,
        )
        .bind(supplier_product.id().number() as i64)
        .bind(supplier_product.product_id().number() as i64)
        .bind(supplier_product.organization_id().number() as i64)
        .bind(supplier_product.sku())
        .bind(supplier_product.price())
        .fetch_optional(&mut *conn)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db_error| db_error.code().as_deref() == Some("23503"))
            {
                return ProductBusinessErrors::organization_not_found();
            }
            error!(
                "Failed to save supplier product {}: {err:?}",
                supplier_product.id()
            );
            ProductBusinessErrors::persist_failed(err)
        })?;

        if let Some(row) = row {
            return Ok(row.into());
        }

        let row = sqlx::query_as::<_, SupplierProductRow>(
            r#"
                SELECT id, product_id, organization_id, sku,
                       price::DOUBLE PRECISION AS price
                FROM supplier_products
                WHERE product_id = $1 AND organization_id = $2
            "#,
        )
        .bind(supplier_product.product_id().number() as i64)
        .bind(supplier_product.organization_id().number() as i64)
        .fetch_one(&mut *conn)
        .await
        .map_err(|err| {
            error!("Failed to retrieve existing supplier product: {err:?}");
            ProductBusinessErrors::query_failed(err)
        })?;

        Ok(row.into())
    }
}
