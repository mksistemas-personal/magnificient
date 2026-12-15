use crate::domain::SupplierProduct;
use async_trait::async_trait;
use shared::entities::BusinessError;
use sqlx::PgConnection;

#[async_trait]
pub trait SupplierProductRepository: Send + Sync {
    async fn save_or_update(
        &self,
        conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError>;
}
