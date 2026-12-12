use crate::domain::{OrganizationId, SupplierProduct, SupplierProductRepository};
use async_trait::async_trait;
use shared::entities::BusinessError;
use sqlx::PgConnection;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

#[derive(Debug, Clone, Default)]
pub struct InMemorySupplierProductRepository {
    organization_ids: Arc<Vec<OrganizationId>>,
    items: Arc<RwLock<HashMap<(u64, u64), SupplierProduct>>>,
}

impl InMemorySupplierProductRepository {
    pub fn new(organization_ids: Vec<OrganizationId>) -> Self {
        Self {
            organization_ids: Arc::new(organization_ids),
            items: Arc::default(),
        }
    }
}

#[async_trait]
impl SupplierProductRepository for InMemorySupplierProductRepository {
    async fn find_active_organization_ids(
        &self,
        _conn: &mut PgConnection,
    ) -> Result<Vec<OrganizationId>, BusinessError> {
        Ok(self.organization_ids.as_ref().clone())
    }

    async fn save_if_absent(
        &self,
        _conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError> {
        let key = (
            supplier_product.product_id().number(),
            supplier_product.organization_id().number(),
        );
        let mut items = self
            .items
            .write()
            .expect("supplier product repository lock poisoned");
        Ok(items
            .entry(key)
            .or_insert_with(|| supplier_product.clone())
            .clone())
    }
}
