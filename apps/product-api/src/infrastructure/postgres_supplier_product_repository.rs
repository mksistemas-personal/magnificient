use crate::domain::{
    OrganizationId, SupplierId, SupplierProduct, SupplierProductId, SupplierProductRepository,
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
    supplier_id: i64,
    product_id: i64,
    organization_id: Option<i64>,
    sku: Option<String>,
    price: Option<f64>,
}

impl From<SupplierProductRow> for SupplierProduct {
    fn from(row: SupplierProductRow) -> Self {
        Self::new(
            SupplierProductId::new(TSID::from(row.id as u64)),
            SupplierId::new(TSID::from(row.supplier_id as u64)),
            crate::domain::ProductId::new(TSID::from(row.product_id as u64)),
            row.organization_id
                .map(|id| OrganizationId::new(TSID::from(id as u64))),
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
    async fn save_or_update(
        &self,
        conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError> {
        let row = match supplier_product.organization_id() {
            Some(organization_id) => {
                sqlx::query_as::<_, SupplierProductRow>(
                    r#"
                        INSERT INTO supplier_products
                            (id, supplier_id, product_id, organization_id, sku, price)
                        VALUES ($1, $2, $3, $4, $5, $6)
                        ON CONFLICT (supplier_id, product_id, organization_id)
                            WHERE supplier_id IS NOT NULL AND organization_id IS NOT NULL
                        DO UPDATE SET sku = EXCLUDED.sku, price = EXCLUDED.price
                        RETURNING id, supplier_id, product_id, organization_id, sku,
                                  price::DOUBLE PRECISION AS price
                    "#,
                )
                .bind(supplier_product.id().number() as i64)
                .bind(supplier_product.supplier_id().number() as i64)
                .bind(supplier_product.product_id().number() as i64)
                .bind(organization_id.number() as i64)
                .bind(supplier_product.sku())
                .bind(supplier_product.price())
                .fetch_one(&mut *conn)
                .await
            }
            None => {
                sqlx::query_as::<_, SupplierProductRow>(
                    r#"
                        INSERT INTO supplier_products
                            (id, supplier_id, product_id, organization_id, sku, price)
                        VALUES ($1, $2, $3, NULL, $4, $5)
                        ON CONFLICT (supplier_id, product_id)
                            WHERE supplier_id IS NOT NULL AND organization_id IS NULL
                        DO UPDATE SET sku = EXCLUDED.sku, price = EXCLUDED.price
                        RETURNING id, supplier_id, product_id, organization_id, sku,
                                  price::DOUBLE PRECISION AS price
                    "#,
                )
                .bind(supplier_product.id().number() as i64)
                .bind(supplier_product.supplier_id().number() as i64)
                .bind(supplier_product.product_id().number() as i64)
                .bind(supplier_product.sku())
                .bind(supplier_product.price())
                .fetch_one(&mut *conn)
                .await
            }
        }
        .map_err(|err| {
            error!(
                "Failed to save supplier product {}: {err:?}",
                supplier_product.id()
            );
            ProductBusinessErrors::persist_failed(err)
        })?;

        Ok(row.into())
    }
}
