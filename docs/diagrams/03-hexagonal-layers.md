# Camadas Hexagonais (organização interna de cada serviço)

```mermaid
graph TD
    subgraph Outer["organization-api — mesmo padrão nos 4 serviços"]
        subgraph Adapters["adapters/"]
            HTTP_IN["api/handlers.rs\nAxum HTTP handlers\nDTOs de entrada/saída"]
            CONSUMER["consumer/\nAMQP MessageHandler\nContext pipeline"]
        end

        subgraph AppStateBox["adapters/api/state.rs"]
            STATE["AppState\nArc de cada use case\nDatabaseConnection\nRabbitMqPublisher"]
        end

        subgraph Application["application/"]
            SERVICES["Use Case Services\nAddOrganizationService\nUpdateOrganizationService\nDeleteOrganizationService\nGetOrganizationByIdService\nFindAllOrganizationsService\nLink/Unlink Services"]
            PERSISTENCE["OrganizationPersistence\nfacade sobre repository trait\ngerencia conexão/transação"]
        end

        subgraph Domain["domain/"]
            ENTITIES["Organization\nOrganizationLink\nOrganizationEntityType"]
            REPO_TRAIT["OrganizationRepository\ntrait — porta de saída"]
        end

        subgraph Infrastructure["infrastructure/"]
            POSTGRES["PostgresOrganizationRepository\nSQLx + PgPool"]
            INMEMORY["InMemoryOrganizationRepository\ntestes"]
            RABBITMQ_SEED["rabbitmq_seed.rs\ndeclaração de exchanges/queues"]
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

