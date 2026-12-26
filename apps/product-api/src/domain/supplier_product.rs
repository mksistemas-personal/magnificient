use crate::domain::{OrganizationId, ProductId};
use shared::entities::EntityId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SupplierProductMarker;

pub type SupplierProductId = EntityId<SupplierProductMarker>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SupplierMarker;

pub type SupplierId = EntityId<SupplierMarker>;

#[derive(Debug, Clone, PartialEq)]
pub struct SupplierProduct {
    id: SupplierProductId,
    supplier_id: SupplierId,
    product_id: ProductId,
    organization_id: Option<OrganizationId>,
    sku: Option<String>,
    price: Option<f64>,
}

impl SupplierProduct {
    pub fn new(
        id: SupplierProductId,
        supplier_id: SupplierId,
        product_id: ProductId,
        organization_id: Option<OrganizationId>,
        sku: Option<String>,
        price: Option<f64>,
    ) -> Self {
        Self {
            id,
            supplier_id,
            product_id,
            organization_id,
            sku,
            price,
        }
    }

    pub fn id(&self) -> SupplierProductId {
        self.id
    }

    pub fn supplier_id(&self) -> SupplierId {
        self.supplier_id
    }

    pub fn product_id(&self) -> ProductId {
        self.product_id
    }

    pub fn organization_id(&self) -> Option<OrganizationId> {
        self.organization_id
    }

    pub fn sku(&self) -> Option<&str> {
        self.sku.as_deref()
    }

    pub fn price(&self) -> Option<f64> {
        self.price
    }
}
