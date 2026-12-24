ALTER TABLE supplier_products
    ADD COLUMN IF NOT EXISTS supplier_id BIGINT;

DROP INDEX IF EXISTS uq_supplier_products_product_organization;
DROP INDEX IF EXISTS uq_supplier_products_product_without_organization;

CREATE UNIQUE INDEX IF NOT EXISTS uq_supplier_products_supplier_product_organization
    ON supplier_products (supplier_id, product_id, organization_id)
    WHERE supplier_id IS NOT NULL AND organization_id IS NOT NULL;

CREATE UNIQUE INDEX IF NOT EXISTS uq_supplier_products_supplier_product_without_organization
    ON supplier_products (supplier_id, product_id)
    WHERE supplier_id IS NOT NULL AND organization_id IS NULL;