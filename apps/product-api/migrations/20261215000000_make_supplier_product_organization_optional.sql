ALTER TABLE supplier_products
    ALTER COLUMN organization_id DROP NOT NULL;

ALTER TABLE supplier_products
    DROP CONSTRAINT IF EXISTS uq_supplier_products_product_organization;

CREATE UNIQUE INDEX IF NOT EXISTS uq_supplier_products_product_organization
    ON supplier_products (product_id, organization_id)
    WHERE organization_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_supplier_products_product_without_organization
    ON supplier_products (product_id)
    WHERE organization_id IS NULL;