use crate::domain::{SupplierProduct, SupplierProductRepository};
use database::{ConnectionExecutor, UnitOfWork};
use shared::entities::BusinessError;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct ProductSupplierPersistence {
    repository: Arc<dyn SupplierProductRepository>,
    executor: ConnectionExecutor,
}

impl ProductSupplierPersistence {
    pub fn new(repository: impl SupplierProductRepository + 'static, pool: PgPool) -> Self {
        Self {
            repository: Arc::new(repository),
            executor: ConnectionExecutor::new(pool),
        }
    }

    pub fn new_without_pool(repository: impl SupplierProductRepository + 'static) -> Self {
        Self {
            repository: Arc::new(repository),
            executor: ConnectionExecutor::new_without_pool(),
        }
    }

    pub fn with_unit_of_work(mut self, unit_of_work: UnitOfWork) -> Self {
        self.executor = self.executor.with_unit_of_work(unit_of_work);
        self
    }

    pub async fn save_or_update(
        &self,
        supplier_product: SupplierProduct,
    ) -> Result<SupplierProduct, BusinessError> {
        let repository = Arc::clone(&self.repository);
        self.executor
            .run(move |conn| {
                Box::pin(async move { repository.save_or_update(conn, &supplier_product).await })
            })
            .await
    }
}
