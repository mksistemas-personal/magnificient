# client-api — Repositório e Persistence Facade

```mermaid
classDiagram
    class ClientRepository {
        <<trait>>
        +save(conn, client) Result~Client~
        +find_by_id(conn, id) Result~Client~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Client~~
    }

    class PostgresClientRepository {
        +new() Self
    }

    class InMemoryClientRepository {
        -Arc~Mutex~Vec~Client~~~ clients
        +new() Self
    }

    class ClientPersistence {
        -Arc~dyn ClientRepository~ repository
        -Arc~dyn AddressRepository~ address_repository
        -ConnectionExecutor executor
        +new(repo, addr_repo, pool) Self
        +new_without_pool(repo, addr_repo) Self
        +with_unit_of_work(uow) Self
        +save(client) Result~Client~
        +find_by_id(id) Result~Client~
        +delete(id, updated_by) Result~()~
        +find_page(name, organization_id, page) Result~Page~Client~~
    }

    class ConnectionExecutor {
        -PgPool pool
        -Option~UnitOfWork~ unit_of_work
        +run(closure) Result~T~
    }

    class UnitOfWork {
        +with_schema(schema) UnitOfWork
    }

    ClientRepository <|.. PostgresClientRepository : implementa
    ClientRepository <|.. InMemoryClientRepository : implementa testes
    ClientPersistence --> ClientRepository : Arc~dyn~
    ClientPersistence --> ConnectionExecutor : executor
    ConnectionExecutor --> UnitOfWork : opcional tenant schema
```
