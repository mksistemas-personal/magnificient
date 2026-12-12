use crate::domain::{OrganizationId, Product, ProductId, SupplierProduct};

#[derive(Debug, Clone)]
pub struct CreateSupplierProductRequest {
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

pub struct ProductLoadedContextData {
    pub request: CreateSupplierProductRequest,
    pub product: Product,
}

pub struct OrganizationsResolvedContextData {
    pub product: Product,
    pub organization_ids: Vec<OrganizationId>,
    pub sku: Option<String>,
    pub price: Option<f64>,
}

pub struct BuiltContextData {
    pub supplier_products: Vec<SupplierProduct>,
}
