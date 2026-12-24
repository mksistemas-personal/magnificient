use super::data::{BuiltContextData, InitialContextData, ValidatedContextData};
use super::states::{Built, Initial, Validated};
use crate::application::{ProductBusinessErrors, ProductSupplierPersistence};
use crate::domain::{SupplierProduct, SupplierProductId};
use async_trait::async_trait;
use shared::entities::{BusinessError, Context};
use tsid::create_tsid;

pub trait ValidateInitialContext {
    fn validate(self) -> Result<Context<Validated, ValidatedContextData>, BusinessError>;
}

impl ValidateInitialContext for Context<Initial, InitialContextData> {
    fn validate(self) -> Result<Context<Validated, ValidatedContextData>, BusinessError> {
        if !self.data.request.supplier_id.is_valid() {
            return Err(BusinessError::invalid_data(
                ProductBusinessErrors::SUPPLIER_ID_INVALID,
            ));
        }
        if !self.data.request.product_id.is_valid() {
            return Err(ProductBusinessErrors::not_found(
                self.data.request.product_id.value(),
            ));
        }
        if self
            .data
            .request
            .organization_id
            .is_some_and(|id| !id.is_valid())
        {
            return Err(BusinessError::invalid_data(
                ProductBusinessErrors::ORGANIZATION_ID_INVALID,
            ));
        }

        Ok(Context::new(ValidatedContextData {
            request: self.data.request,
        }))
    }
}

pub trait BuildSupplierProductContext {
    fn build(self) -> Context<Built, BuiltContextData>;
}

impl BuildSupplierProductContext for Context<Validated, ValidatedContextData> {
    fn build(self) -> Context<Built, BuiltContextData> {
        let request = self.data.request;
        let supplier_product = SupplierProduct::new(
            SupplierProductId::new(create_tsid()),
            request.supplier_id,
            request.product_id,
            request.organization_id,
            request.sku,
            request.price,
        );
        Context::new(BuiltContextData { supplier_product })
    }
}

#[async_trait]
pub trait PersistSupplierProductContext {
    async fn save(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Vec<SupplierProduct>, BusinessError>;
}

#[async_trait]
impl PersistSupplierProductContext for Context<Built, BuiltContextData> {
    async fn save(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Vec<SupplierProduct>, BusinessError> {
        Ok(vec![
            persistence
                .save_or_update(self.data.supplier_product)
                .await?,
        ])
    }
}
