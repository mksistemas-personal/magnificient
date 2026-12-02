# supplier-api — Repositório e Persistence Facade

```mermaid
classDiagram
    class SupplierRepository {
        <<trait>>
        +save(conn, supplier) Result~Supplier~
        +find_by_id(conn, id) Result~Supplier~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Supplier~~
    }

    class PostgresSupplierRepository {
        +new() Self
    }

    class InMemorySupplierRepository {
        -Arc~Mutex~Vec~Supplier~~~ suppliers
        +new() Self
    }

    class SupplierPersistence {
        -Arc~dyn SupplierRepository~ repository
        -Arc~dyn AddressRepository~ address_repository
        -ConnectionExecutor executor
        +new(repo, addr_repo, pool) Self
        +new_without_pool(repo, addr_repo) Self
        +with_unit_of_work(uow) Self
        +save(supplier) Result~Supplier~
        +find_by_id(id) Result~Supplier~
        +delete(id, updated_by) Result~()~
        +find_page(name, organization_id, page) Result~Page~Supplier~~
    }

    class ConnectionExecutor {
        -PgPool pool
        -Option~UnitOfWork~ unit_of_work
        +run(closure) Result~T~
    }

    class UnitOfWork {
        +with_schema(schema) UnitOfWork
    }

    SupplierRepository <|.. PostgresSupplierRepository : implementa
    SupplierRepository <|.. InMemorySupplierRepository : implementa testes
    SupplierPersistence --> SupplierRepository : Arc~dyn~
    SupplierPersistence --> ConnectionExecutor : executor
    ConnectionExecutor --> UnitOfWork : opcional tenant schema
```
