# supplier-api — Camadas Hexagonais

```mermaid
graph TD
    subgraph Outer["supplier-api"]
        subgraph Adapters["adapters/"]
            HTTP_IN["api/handlers.rs\ncreate_supplier\nupdate_supplier\ndelete_supplier\nget_supplier\nfind_suppliers"]
            CONSUMER["consumer/\nOrganizationEventHandler\nDeleteOrganization → delete cascade"]
        end

        subgraph AppStateBox["adapters/api/state.rs"]
            STATE["AppState\ncreate_supplier\nupdate_supplier\ndelete_supplier\ndelete_organization_suppliers\nget_supplier\nfind_suppliers\nRabbitMqPublisher"]
        end

        subgraph Application["application/"]
            SERVICES["CreateSupplierService\nUpdateSupplierService\nDeleteSupplierService\nGetSupplierByIdService\nFindSuppliersService\nDeleteOrganizationSuppliersService"]
            PERSISTENCE["SupplierPersistence\nSupplierRepository + AddressRepository\nConnectionExecutor"]
        end

        subgraph Domain["domain/"]
            ENTITIES["Supplier\nSupplierId\nOrganizationId"]
            REPO_TRAIT["SupplierRepository trait\nporta de saída"]
        end

        subgraph Infrastructure["infrastructure/"]
            POSTGRES["PostgresSupplierRepository"]
            INMEMORY["InMemorySupplierRepository\ntestes"]
            ADDR_REPO["PostgresAddressRepository"]
            RMQ_SEED["rabbitmq_seed.rs\nsupplier.input / supplier.output\nbinding organization.output"]
        end
    end

    HTTP_IN     --> STATE
    CONSUMER    --> STATE
    STATE       --> SERVICES
    SERVICES    --> PERSISTENCE
    SERVICES    --> ENTITIES
    PERSISTENCE --> REPO_TRAIT
    REPO_TRAIT  --> POSTGRES
    REPO_TRAIT  --> INMEMORY
    PERSISTENCE --> ADDR_REPO
```
