# client-api — Entidades de Domínio

```mermaid
classDiagram
    class Client {
        +ClientId id
        +OrganizationId organization_id
        +String name
        +Option~String~ nickname
        +Option~Address~ second_address
        +Option~AuditFields~ audit
        +new(id, organization_id, name, nickname, second_address) Client
        +with_audit(audit) Client
        +with_second_address(addr) Client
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

    class ClientRepository {
        <<trait>>
        +save(conn, client) Result~Client~
        +find_by_id(conn, id) Result~Client~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Client~~
    }

    Client "1" --> "0..1" Address : second_address
    Client --> EntityId : id ClientMarker
    Client --> EntityId : organization_id OrganizationMarker
    ClientRepository ..> Client : opera sobre
```
