# client-api — Camadas Hexagonais

```mermaid
graph TD
    subgraph Outer["client-api"]
        subgraph Adapters["adapters/"]
            HTTP_IN["api/handlers.rs\ncreate_client\nupdate_client\ndelete_client\nget_client\nfind_clients"]
            CONSUMER["consumer/\nOrganizationEventHandler\nDeleteOrganization → delete cascade"]
        end

        subgraph AppStateBox["adapters/api/state.rs"]
            STATE["AppState\ncreate_client\nupdate_client\ndelete_client\ndelete_organization_clients\nget_client\nfind_clients\nRabbitMqPublisher"]
        end

        subgraph Application["application/"]
            SERVICES["CreateClientService\nUpdateClientService\nDeleteClientService\nGetClientByIdService\nFindClientsService\nDeleteOrganizationClientsService"]
            PERSISTENCE["ClientPersistence\nClientRepository + AddressRepository\nConnectionExecutor"]
        end

        subgraph Domain["domain/"]
            ENTITIES["Client\nClientId\nOrganizationId"]
            REPO_TRAIT["ClientRepository trait\nporta de saída"]
        end

        subgraph Infrastructure["infrastructure/"]
            POSTGRES["PostgresClientRepository"]
            INMEMORY["InMemoryClientRepository\ntestes"]
            ADDR_REPO["PostgresAddressRepository"]
            RMQ_SEED["rabbitmq_seed.rs\nclient.input / client.output\nbinding organization.output"]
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
