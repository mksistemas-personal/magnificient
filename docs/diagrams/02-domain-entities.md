# Entidades de Domínio e seus Campos

```mermaid
classDiagram
    class Organization {
        +OrganizationId id
        +String name
        +Document document
        +Option~Address~ address
        +Option~AuditFields~ audit
        +new(id, name, document) Organization
        +with_address(address) Organization
        +update(name, updated_by)
    }

    class OrganizationLink {
        +TSID id
        +OrganizationId organization_id
        +TSID entity_id
        +OrganizationEntityType entity_type
        +DateTime linked_at
        +DateTime created_at
        +String created_by
    }

    class OrganizationEntityType {
        <<enumeration>>
        Client
        Supplier
        Product
    }

    class Client {
        +ClientId id
        +OrganizationId organization_id
        +String name
        +Option~String~ nickname
        +Option~Address~ second_address
        +Option~AuditFields~ audit
        +update(org_id, name, nickname, addr, updated_by)
    }

    class Supplier {
        +SupplierId id
        +OrganizationId organization_id
        +String name
        +Option~String~ nickname
        +Option~Address~ second_address
        +Option~AuditFields~ audit
    }

    class Product {
        +ProductId id
        +OrganizationId organization_id
        +String name
        +Option~String~ description
        +Option~String~ sku
        +Option~f64~ price
        +Option~AuditFields~ audit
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

    class Document {
        +String value
        +DocumentType document_type
        +Option~Country~ country
    }

    class DocumentType {
        <<enumeration>>
        Cnpj
        Cpf
        Passport
        Other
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

    Organization "1" --> "0..1" Address : address
    Organization "1" --> "1" Document : document
    Organization "1" --> "0..*" OrganizationLink : links
    OrganizationLink --> OrganizationEntityType : entity_type
    Client "1" --> "0..1" Address : second_address
    Supplier "1" --> "0..1" Address : second_address
    Document --> DocumentType : document_type
    Organization --> EntityId : id (OrganizationMarker)
    Client --> EntityId : id (ClientMarker)
    Supplier --> EntityId : id (SupplierMarker)
    Product --> EntityId : id (ProductMarker)
```
