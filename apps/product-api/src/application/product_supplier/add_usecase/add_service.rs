use super::data::{CreateSupplierProductRequest, InitialContextData};
use super::states::Initial;
use super::steps::{
    BuildSupplierProductsContext, LoadProductContext, PersistSupplierProductsContext,
    ResolveOrganizationsContext, ValidateInitialContext,
};
use crate::application::{ProductPersistence, ProductSupplierPersistence};
use crate::domain::SupplierProduct;
use async_trait::async_trait;
use shared::entities::{AsyncAddEntityUseCase, BusinessError, Context};

#[derive(Clone)]
pub struct CreateSupplierProductService {
    product_persistence: ProductPersistence,
    supplier_product_persistence: ProductSupplierPersistence,
}

impl CreateSupplierProductService {
    pub fn new(
        product_persistence: ProductPersistence,
        supplier_product_persistence: ProductSupplierPersistence,
    ) -> Self {
        Self {
            product_persistence,
            supplier_product_persistence,
        }
    }

    pub async fn execute(
        &self,
        request: CreateSupplierProductRequest,
    ) -> Result<Vec<SupplierProduct>, BusinessError> {
        <Self as AsyncAddEntityUseCase<CreateSupplierProductRequest, Vec<SupplierProduct>>>::execute(
            self, request,
        )
        .await
    }
}

#[async_trait]
impl AsyncAddEntityUseCase<CreateSupplierProductRequest, Vec<SupplierProduct>>
    for CreateSupplierProductService
{
    async fn execute(
        &self,
        request: CreateSupplierProductRequest,
    ) -> Result<Vec<SupplierProduct>, BusinessError> {
        Context::<Initial, _>::new(InitialContextData { request })
            .validate()?
            .load_product(&self.product_persistence)
            .await?
            .resolve_organizations(&self.supplier_product_persistence)
            .await?
            .build()
            .save(&self.supplier_product_persistence)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{ProductPersistence, ProductSupplierPersistence};
    use crate::domain::{OrganizationId, Product, ProductId};
    use crate::infrastructure::{InMemoryProductRepository, InMemorySupplierProductRepository};
    use tsid::{TSID, create_tsid};

    fn organization_id(value: u64) -> OrganizationId {
        OrganizationId::new(TSID::from(value))
    }

    async fn service_with_product(
        organization_ids: Vec<OrganizationId>,
    ) -> (CreateSupplierProductService, Product) {
        let product = Product::new(
            ProductId::new(create_tsid()),
            organization_id(10),
            "Test product",
            None,
            Some("SKU-1".to_owned()),
            Some(25.5),
        );
        let product_persistence =
            ProductPersistence::new_without_pool(InMemoryProductRepository::new());
        product_persistence
            .save(product.clone())
            .await
            .expect("product should be saved");
        let supplier_product_persistence = ProductSupplierPersistence::new_without_pool(
            InMemorySupplierProductRepository::new(organization_ids),
        );
        (
            CreateSupplierProductService::new(product_persistence, supplier_product_persistence),
            product,
        )
    }

    #[tokio::test]
    async fn creates_supplier_product_for_each_active_organization_and_is_idempotent() {
        let organizations = vec![
            organization_id(10),
            organization_id(20),
            organization_id(30),
        ];
        let (service, product) = service_with_product(organizations.clone()).await;
        let request = CreateSupplierProductRequest {
            product_id: product.id(),
            organization_id: None,
            sku: Some("SUPPLIER-SKU".to_owned()),
            price: Some(31.75),
        };

        let first = service
            .execute(request.clone())
            .await
            .expect("first call should succeed");
        let second = service
            .execute(request)
            .await
            .expect("second call should succeed");

        assert_eq!(first.len(), organizations.len());
        assert_eq!(second, first);
        assert!(first.iter().all(|item| item.product_id() == product.id()));
        assert!(organizations.iter().all(|organization_id| {
            first
                .iter()
                .any(|item| item.organization_id() == *organization_id)
        }));
        assert!(first.iter().all(|item| item.sku() == Some("SUPPLIER-SKU")));
        assert!(first.iter().all(|item| item.price() == Some(31.75)));
    }

    #[tokio::test]
    async fn creates_supplier_product_only_for_requested_organization() {
        let organizations = vec![organization_id(10), organization_id(20)];
        let (service, product) = service_with_product(organizations).await;

        let created = service
            .execute(CreateSupplierProductRequest {
                product_id: product.id(),
                organization_id: Some(organization_id(20)),
                sku: Some("SUPPLIER-SKU".to_owned()),
                price: Some(31.75),
            })
            .await
            .expect("request should succeed");

        assert_eq!(created.len(), 1);
        assert_eq!(created[0].organization_id(), organization_id(20));
    }

    #[tokio::test]
    async fn rejects_an_unregistered_requested_organization() {
        let (service, product) = service_with_product(vec![organization_id(10)]).await;

        let result = service
            .execute(CreateSupplierProductRequest {
                product_id: product.id(),
                organization_id: Some(organization_id(20)),
                sku: None,
                price: None,
            })
            .await;

        assert!(result.is_err());
    }
}
