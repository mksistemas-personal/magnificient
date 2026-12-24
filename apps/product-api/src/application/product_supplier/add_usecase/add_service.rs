use super::data::{CreateSupplierProductRequest, InitialContextData};
use super::states::Initial;
use super::steps::{
    BuildSupplierProductContext, PersistSupplierProductContext, ValidateInitialContext,
};
use crate::application::ProductSupplierPersistence;
use crate::domain::SupplierProduct;
use async_trait::async_trait;
use shared::entities::{AsyncAddEntityUseCase, BusinessError, Context};

#[derive(Clone)]
pub struct CreateSupplierProductService {
    supplier_product_persistence: ProductSupplierPersistence,
}

impl CreateSupplierProductService {
    pub fn new(supplier_product_persistence: ProductSupplierPersistence) -> Self {
        Self {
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
            .build()
            .save(&self.supplier_product_persistence)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ProductSupplierPersistence;
    use crate::domain::{OrganizationId, ProductId, SupplierId};
    use crate::infrastructure::InMemorySupplierProductRepository;
    use tsid::{TSID, create_tsid};

    fn organization_id(value: u64) -> OrganizationId {
        OrganizationId::new(TSID::from(value))
    }

    fn supplier_id(value: u64) -> SupplierId {
        SupplierId::new(TSID::from(value))
    }

    fn service() -> CreateSupplierProductService {
        let supplier_product_persistence = ProductSupplierPersistence::new_without_pool(
            InMemorySupplierProductRepository::default(),
        );
        CreateSupplierProductService::new(supplier_product_persistence)
    }

    #[tokio::test]
    async fn creates_and_updates_supplier_product_without_organization() {
        let service = service();
        let supplier_id = supplier_id(10);
        let product_id = ProductId::new(create_tsid());
        let first = service
            .execute(CreateSupplierProductRequest {
                supplier_id,
                product_id,
                organization_id: None,
                sku: Some("SUPPLIER-SKU".to_owned()),
                price: Some(31.75),
            })
            .await
            .expect("request should create an unscoped supplier product");
        let updated = service
            .execute(CreateSupplierProductRequest {
                supplier_id,
                product_id,
                organization_id: None,
                sku: Some("UPDATED-SKU".to_owned()),
                price: Some(42.0),
            })
            .await
            .expect("request should update the unscoped supplier product");

        assert_eq!(first.len(), 1);
        assert_eq!(first[0].supplier_id(), supplier_id);
        assert_eq!(first[0].organization_id(), None);
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].id(), first[0].id());
        assert_eq!(updated[0].sku(), Some("UPDATED-SKU"));
        assert_eq!(updated[0].price(), Some(42.0));
    }

    #[tokio::test]
    async fn creates_supplier_product_with_requested_organization_without_resolving_it() {
        let service = service();
        let supplier_id = supplier_id(10);
        let product_id = ProductId::new(create_tsid());
        let requested_organization_id = organization_id(20);

        let created = service
            .execute(CreateSupplierProductRequest {
                supplier_id,
                product_id,
                organization_id: Some(requested_organization_id),
                sku: Some("SUPPLIER-SKU".to_owned()),
                price: Some(31.75),
            })
            .await
            .expect("request should succeed without resolving the organization");

        assert_eq!(created.len(), 1);
        assert_eq!(created[0].product_id(), product_id);
        assert_eq!(created[0].supplier_id(), supplier_id);
        assert_eq!(
            created[0].organization_id(),
            Some(requested_organization_id)
        );
    }

    #[tokio::test]
    async fn organization_scoped_product_is_not_updated_by_unscoped_request() {
        let service = service();
        let supplier_id = supplier_id(10);
        let product_id = ProductId::new(create_tsid());
        let organization_id = organization_id(20);
        let initial = service
            .execute(CreateSupplierProductRequest {
                supplier_id,
                product_id,
                organization_id: Some(organization_id),
                sku: Some("SCOPED-SKU".to_owned()),
                price: Some(12.0),
            })
            .await
            .expect("scoped supplier product should be created");
        let unscoped = service
            .execute(CreateSupplierProductRequest {
                supplier_id,
                product_id,
                organization_id: None,
                sku: Some("UNSCOPED-SKU".to_owned()),
                price: Some(19.5),
            })
            .await
            .expect("unscoped supplier product should be created separately");

        assert_eq!(initial[0].sku(), Some("SCOPED-SKU"));
        assert_eq!(unscoped.len(), 1);
        assert_eq!(unscoped[0].organization_id(), None);
        assert_ne!(unscoped[0].id(), initial[0].id());
    }

    #[tokio::test]
    async fn different_suppliers_keep_separate_supplier_products() {
        let service = service();
        let product_id = ProductId::new(create_tsid());
        let first_supplier_id = supplier_id(10);
        let second_supplier_id = supplier_id(11);

        let first = service
            .execute(CreateSupplierProductRequest {
                supplier_id: first_supplier_id,
                product_id,
                organization_id: None,
                sku: Some("FIRST-SUPPLIER-SKU".to_owned()),
                price: Some(12.0),
            })
            .await
            .expect("first supplier product should be created");
        let second = service
            .execute(CreateSupplierProductRequest {
                supplier_id: second_supplier_id,
                product_id,
                organization_id: None,
                sku: Some("SECOND-SUPPLIER-SKU".to_owned()),
                price: Some(19.5),
            })
            .await
            .expect("second supplier product should be created separately");

        assert_eq!(first[0].supplier_id(), first_supplier_id);
        assert_eq!(second[0].supplier_id(), second_supplier_id);
        assert_ne!(first[0].id(), second[0].id());
        assert_eq!(first[0].sku(), Some("FIRST-SUPPLIER-SKU"));
        assert_eq!(second[0].sku(), Some("SECOND-SUPPLIER-SKU"));
    }

    #[tokio::test]
    async fn rejects_invalid_supplier_id() {
        let error = service()
            .execute(CreateSupplierProductRequest {
                supplier_id: SupplierId::default(),
                product_id: ProductId::new(create_tsid()),
                organization_id: None,
                sku: None,
                price: None,
            })
            .await
            .expect_err("invalid supplier id should be rejected");

        assert!(error.to_string().contains("product.supplier_id.invalid"));
    }
}
