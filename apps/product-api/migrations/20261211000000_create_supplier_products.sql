CREATE TABLE IF NOT EXISTS supplier_products (
    id BIGINT PRIMARY KEY,
    product_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL,
    sku VARCHAR(120),
    price NUMERIC(15, 2),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_supplier_products_product
        FOREIGN KEY (product_id) REFERENCES products (id),
    CONSTRAINT fk_supplier_products_organization
        FOREIGN KEY (organization_id) REFERENCES organizations (id),
    CONSTRAINT uq_supplier_products_product_organization
        UNIQUE (product_id, organization_id)
);

CREATE INDEX IF NOT EXISTS idx_supplier_products_organization_id
    ON supplier_products (organization_id);