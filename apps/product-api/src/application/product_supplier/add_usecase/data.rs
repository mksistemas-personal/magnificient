use crate::domain::{OrganizationId, ProductId, SupplierId, SupplierProduct};

#[derive(Debug, Clone)]
pub struct CreateSupplierProductRequest {
    pub supplier_id: SupplierId,
    pub product_id: ProductId,
    pub organization_id: Option<OrganizationId>,
    pub sku: Option<String>,
    pub price: Option<f64>,
}

pub struct InitialContextData {
    pub request: CreateSupplierProductRequest,
}

pub struct ValidatedContextData {
    pub request: CreateSupplierProductRequest,
}

pub struct BuiltContextData {
    pub supplier_product: SupplierProduct,
}
