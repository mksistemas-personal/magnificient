use crate::domain::{SupplierProduct, SupplierProductRepository};
use async_trait::async_trait;
use shared::entities::BusinessError;
use sqlx::PgConnection;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

#[derive(Debug, Clone, Default)]
pub struct InMemorySupplierProductRepository {
    items: Arc<RwLock<HashMap<(u64, u64, Option<u64>), SupplierProduct>>>,
}

#[async_trait]
impl SupplierProductRepository for InMemorySupplierProductRepository {
    async fn save_or_update(
        &self,
        _conn: &mut PgConnection,
        supplier_product: &SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError> {
        let key = (
            supplier_product.supplier_id().number(),
            supplier_product.product_id().number(),
            supplier_product
                .organization_id()
                .map(|organization_id| organization_id.number()),
        );
        let mut items = self
            .items
            .write()
            .expect("supplier product repository lock poisoned");
        let existing = items.entry(key).or_insert_with(|| supplier_product.clone());
        *existing = SupplierProduct::new(
            existing.id(),
            supplier_product.supplier_id(),
            supplier_product.product_id(),
            supplier_product.organization_id(),
            supplier_product.sku().map(str::to_owned),
            supplier_product.price(),
        );
        Ok(existing.clone())
    }
}
