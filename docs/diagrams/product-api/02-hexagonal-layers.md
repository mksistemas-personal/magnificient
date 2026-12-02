# product-api — Camadas Hexagonais

> **Diferença em relação a client-api e supplier-api:** `ProductPersistence` não usa `AddressRepository`.

```mermaid
graph TD
    subgraph Outer["product-api"]
        subgraph Adapters["adapters/"]
            HTTP_IN["api/handlers.rs\ncreate_product\nupdate_product\ndelete_product\nget_product\nfind_products"]
            CONSUMER["consumer/\nOrganizationEventHandler\nDeleteOrganization → delete cascade"]
        end

        subgraph AppStateBox["adapters/api/state.rs"]
            STATE["AppState\ncreate_product\nupdate_product\ndelete_product\ndelete_organization_products\nget_product\nfind_products\nRabbitMqPublisher"]
        end

        subgraph Application["application/"]
            SERVICES["CreateProductService\nUpdateProductService\nDeleteProductService\nGetProductByIdService\nFindProductsService\nDeleteOrganizationProductsService"]
            PERSISTENCE["ProductPersistence\nProductRepository apenas\nsem AddressRepository\nConnectionExecutor"]
        end

        subgraph Domain["domain/"]
            ENTITIES["Product\nProductId\nOrganizationId"]
            REPO_TRAIT["ProductRepository trait\nporta de saída"]
        end

        subgraph Infrastructure["infrastructure/"]
            POSTGRES["PostgresProductRepository"]
            INMEMORY["InMemoryProductRepository\ntestes"]
            RMQ_SEED["rabbitmq_seed.rs\nproduct.input / product.output\nbinding organization.output"]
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
```
