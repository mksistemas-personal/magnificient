use super::data::{
    BuiltContextData, InitialContextData, OrganizationsResolvedContextData,
    ProductLoadedContextData, ValidatedContextData,
};
use super::states::{Built, Initial, OrganizationsResolved, ProductLoaded, Validated};
use crate::application::{ProductBusinessErrors, ProductPersistence, ProductSupplierPersistence};
use crate::domain::{SupplierProduct, SupplierProductId};
use async_trait::async_trait;
use shared::entities::{BusinessError, Context};
use tsid::create_tsid;

pub trait ValidateInitialContext {
    fn validate(self) -> Result<Context<Validated, ValidatedContextData>, BusinessError>;
}

impl ValidateInitialContext for Context<Initial, InitialContextData> {
    fn validate(self) -> Result<Context<Validated, ValidatedContextData>, BusinessError> {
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

#[async_trait]
pub trait LoadProductContext {
    async fn load_product(
        self,
        persistence: &ProductPersistence,
    ) -> Result<Context<ProductLoaded, ProductLoadedContextData>, BusinessError>;
}

#[async_trait]
impl LoadProductContext for Context<Validated, ValidatedContextData> {
    async fn load_product(
        self,
        persistence: &ProductPersistence,
    ) -> Result<Context<ProductLoaded, ProductLoadedContextData>, BusinessError> {
        let product = persistence
            .find_by_id(self.data.request.product_id.value())
            .await?;
        Ok(Context::new(ProductLoadedContextData {
            request: self.data.request,
            product,
        }))
    }
}

#[async_trait]
pub trait ResolveOrganizationsContext {
    async fn resolve_organizations(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Context<OrganizationsResolved, OrganizationsResolvedContextData>, BusinessError>;
}

#[async_trait]
impl ResolveOrganizationsContext for Context<ProductLoaded, ProductLoadedContextData> {
    async fn resolve_organizations(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Context<OrganizationsResolved, OrganizationsResolvedContextData>, BusinessError>
    {
        let active_organization_ids = persistence.find_active_organization_ids().await?;
        let organization_ids = match self.data.request.organization_id {
            Some(organization_id) => {
                if !active_organization_ids.contains(&organization_id) {
                    return Err(ProductBusinessErrors::organization_not_found());
                }
                vec![organization_id]
            }
            None => active_organization_ids,
        };

        Ok(Context::new(OrganizationsResolvedContextData {
            product: self.data.product,
            organization_ids,
            sku: self.data.request.sku,
            price: self.data.request.price,
        }))
    }
}

pub trait BuildSupplierProductsContext {
    fn build(self) -> Context<Built, BuiltContextData>;
}

impl BuildSupplierProductsContext
    for Context<OrganizationsResolved, OrganizationsResolvedContextData>
{
    fn build(self) -> Context<Built, BuiltContextData> {
        let supplier_products = self
            .data
            .organization_ids
            .into_iter()
            .map(|organization_id| {
                SupplierProduct::new(
                    SupplierProductId::new(create_tsid()),
                    self.data.product.id(),
                    organization_id,
                    self.data.sku.clone(),
                    self.data.price,
                )
            })
            .collect();
        Context::new(BuiltContextData { supplier_products })
    }
}

#[async_trait]
pub trait PersistSupplierProductsContext {
    async fn save(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Vec<SupplierProduct>, BusinessError>;
}

#[async_trait]
impl PersistSupplierProductsContext for Context<Built, BuiltContextData> {
    async fn save(
        self,
        persistence: &ProductSupplierPersistence,
    ) -> Result<Vec<SupplierProduct>, BusinessError> {
        let mut saved = Vec::with_capacity(self.data.supplier_products.len());
        for supplier_product in self.data.supplier_products {
            saved.push(persistence.save_if_absent(supplier_product).await?);
        }
        Ok(saved)
    }
}
