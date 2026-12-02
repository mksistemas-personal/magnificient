# organization-api — Entidades de Domínio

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
        +with_audit(audit) Organization
        +update(name, updated_by)
        +set_address(address)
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

    class LinkedEntity {
        +TSID id
        +OrganizationEntityType entity_type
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

    Organization "1" --> "1" Document : document
    Organization "1" --> "0..1" Address : address
    Organization "1" --> "0..*" OrganizationLink : links
    OrganizationLink --> OrganizationEntityType : entity_type
    OrganizationLink --> LinkedEntity : projeta para
    Document --> DocumentType : document_type
    Organization --> EntityId : id OrganizationMarker
```
