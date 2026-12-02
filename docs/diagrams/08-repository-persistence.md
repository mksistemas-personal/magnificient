# Repositório e Persistence Facade

```mermaid
classDiagram
    class OrganizationRepository {
        <<trait>>
        +save(conn, org) Result~Organization~
        +find_by_id(conn, id) Result~Organization~
        +delete(conn, id, updated_by) Result~()~
        +find_all(conn, name, page) Result~Vec~Organization~~
        +count(conn, name) Result~u64~
        +link_entity(conn, link) Result~OrganizationLink~
        +unlink_entity(conn, entity_id, type) Result~()~
        +find_links_by_organization_id(conn, org_id) Result~Vec~OrganizationLink~~
    }

    class PostgresOrganizationRepository {
        -PgPool pool
        +new(pool) Self
        +from_connection(db) Self
    }

    class InMemoryOrganizationRepository {
        -Arc~Mutex~Vec~Organization~~~ organizations
        -Arc~Mutex~Vec~OrganizationLink~~~ links
        +new() Self
        +clone() Self
    }

    class OrganizationPersistence {
        -Arc~dyn OrganizationRepository~ repository
        -Option~Arc~dyn AddressRepository~~ address_repository
        -ConnectionExecutor executor
        +new(repo, pool) Self
        +new_without_pool(repo) Self
        +with_address_repository(repo) Self
        +with_unit_of_work(uow) Self
        +save(org) Result~Organization~
        +find_by_id(id) Result~Organization~
        +delete(id, updated_by) Result~()~
        +find_page(name, page) Result~Page~Organization~~
        +link_entity(link) Result~OrganizationLink~
        +unlink_entity(entity_id, type) Result~()~
        +find_links_by_organization_id(org_id) Result~Vec~OrganizationLink~~
    }

    class ConnectionExecutor {
        -PgPool pool
        -Option~UnitOfWork~ unit_of_work
        +run(closure) Result~T~
    }

    class UnitOfWork {
        +with_schema(schema) UnitOfWork
    }

    OrganizationRepository <|.. PostgresOrganizationRepository : implementa
    OrganizationRepository <|.. InMemoryOrganizationRepository : implementa (testes)
    OrganizationPersistence --> OrganizationRepository : Arc~dyn~
    OrganizationPersistence --> ConnectionExecutor : executor
    ConnectionExecutor --> UnitOfWork : opcional (tenant schema)
```
