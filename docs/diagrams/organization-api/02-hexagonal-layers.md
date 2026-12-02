# organization-api — Camadas Hexagonais

```mermaid
graph TD
    subgraph Outer["organization-api"]
        subgraph Adapters["adapters/"]
            HTTP_IN["api/handlers.rs\nAxum HTTP handlers\nDTOs de entrada/saída"]
            CONSUMER["consumer/\nClientEventHandler\nSupplierEventHandler\nProductEventHandler"]
        end

        subgraph AppStateBox["adapters/api/state.rs"]
            STATE["AppState\nArc de cada use case\nlink/unlink services\nDatabaseConnection\nRabbitMqPublisher"]
        end

        subgraph Application["application/"]
            SERVICES["AddOrganizationService\nUpdateOrganizationService\nDeleteOrganizationService\nGetOrganizationByIdService\nFindAllOrganizationsService\nLinkClientOrganizationService\nUnlinkClientOrganizationService\nLinkSupplierOrganizationService\nUnlinkSupplierOrganizationService\nLinkProductOrganizationService\nUnlinkProductOrganizationService"]
            PERSISTENCE["OrganizationPersistence\nfacade — gerencia conexão\ne transação por tenant"]
        end

        subgraph Domain["domain/"]
            ENTITIES["Organization\nOrganizationLink\nOrganizationEntityType\nLinkedEntity"]
            REPO_TRAIT["OrganizationRepository trait\nporta de saída"]
        end

        subgraph Infrastructure["infrastructure/"]
            POSTGRES["PostgresOrganizationRepository\nSQLx + PgPool"]
            INMEMORY["InMemoryOrganizationRepository\ntestes"]
            ADDR_REPO["PostgresAddressRepository"]
            RMQ_SEED["rabbitmq_seed.rs\norganization.input\norganization.output\nbindings client/supplier/product"]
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
