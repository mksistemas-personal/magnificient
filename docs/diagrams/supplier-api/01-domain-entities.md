# supplier-api — Entidades de Domínio

```mermaid
classDiagram
    class Supplier {
        +SupplierId id
        +OrganizationId organization_id
        +String name
        +Option~String~ nickname
        +Option~Address~ second_address
        +Option~AuditFields~ audit
        +new(id, organization_id, name, nickname, second_address) Supplier
        +with_audit(audit) Supplier
        +with_second_address(addr) Supplier
        +update(organization_id, name, nickname, second_address, updated_by)
    }

    class Address {
        +Option~TSID~ id
        +String street
        +String number
        +String complement
        +String neighborhood
        +String city
        +String state
        +String state_code
        +String postal_code
        +String country
        +String country_code
        +Option~AuditFields~ audit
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

    class SupplierRepository {
        <<trait>>
        +save(conn, supplier) Result~Supplier~
        +find_by_id(conn, id) Result~Supplier~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Supplier~~
    }

    Supplier "1" --> "0..1" Address : second_address
    Supplier --> EntityId : id SupplierMarker
    Supplier --> EntityId : organization_id OrganizationMarker
    SupplierRepository ..> Supplier : opera sobre
```
