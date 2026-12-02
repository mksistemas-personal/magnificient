# product-api — Repositório e Persistence Facade

> **Diferença em relação a client-api e supplier-api:** `ProductPersistence` não recebe
> `AddressRepository` pois `Product` não possui endereço.

```mermaid
classDiagram
    class ProductRepository {
        <<trait>>
        +save(conn, product) Result~Product~
        +find_by_id(conn, id) Result~Product~
        +delete(conn, id, updated_by) Result~()~
        +find_page(conn, name, organization_id, page) Result~Page~Product~~
    }

    class PostgresProductRepository {
        +new() Self
    }

    class InMemoryProductRepository {
        -Arc~Mutex~Vec~Product~~~ products
        +new() Self
    }

    class ProductPersistence {
        -Arc~dyn ProductRepository~ repository
        -ConnectionExecutor executor
        +new(repo, pool) Self
        +new_without_pool(repo) Self
        +with_unit_of_work(uow) Self
        +save(product) Result~Product~
        +find_by_id(id) Result~Product~
        +delete(id, updated_by) Result~()~
        +find_page(name, organization_id, page) Result~Page~Product~~
    }

    class ConnectionExecutor {
        -PgPool pool
        -Option~UnitOfWork~ unit_of_work
        +run(closure) Result~T~
    }

    class UnitOfWork {
        +with_schema(schema) UnitOfWork
    }

    ProductRepository <|.. PostgresProductRepository : implementa
    ProductRepository <|.. InMemoryProductRepository : implementa testes
    ProductPersistence --> ProductRepository : Arc~dyn~
    ProductPersistence --> ConnectionExecutor : executor
    ConnectionExecutor --> UnitOfWork : opcional tenant schema
```
