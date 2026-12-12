use crate::domain::{OrganizationId, SupplierProduct};
use async_trait::async_trait;
use shared::entities::BusinessError;
use sqlx::PgConnection;

#[async_trait]
pub trait SupplierProductRepository: Send + Sync {
    async fn find_active_organization_ids(
        &self,
        conn: &mut PgConnection,
    ) -> Result<Vec<OrganizationId>, BusinessError>;

    async fn save_if_absent(
        &self,
        conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError>;
}
