# product-api — Entidades de Domínio

> **Diferença em relação a client-api e supplier-api:** `Product` não possui `Address`.
> Em vez disso tem `description`, `sku` e `price`.

```mermaid
classDiagram
    class Product {
        +ProductId id
        +OrganizationId organization_id
        +String name
        +Option~String~ description
        +Option~String~ sku
        +Option~f64~ price
        +Option~AuditFields~ audit
        +new(id, organization_id, name, description, sku, price) Product
        +with_audit(audit) Product
        +update(organization_id, name, description, sku, price, updated_by)
    }

    class AuditFields {
        +DateTime created_at
        +DateTime updated_at
        +String created_by
        +String updated_by
    }

    class EntityId~Marker~ {
        +TSID inner
        +new(tsid) EntityId
        +value() u64
        +is_valid() bool
    }

    class ProductRepository {
        <<trait>>
        +save(conn, product) Result~Product~
        +find_by_id(conn, id) Result~Product~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Product~~
    }

    Product --> EntityId : id ProductMarker
    Product --> EntityId : organization_id OrganizationMarker
    ProductRepository ..> Product : opera sobre
```
