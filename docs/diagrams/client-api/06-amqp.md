# client-api — Topologia AMQP

```mermaid
graph TD
    subgraph Publish["Publicação"]
        CA_PUB["client-api\npublica ClientEvent\nAddClient / DeleteClient"]
    end

    subgraph ClientOut["client.output (Headers exchange)"]
        CE_OUT["client.output"]
    end

    subgraph Consume["Consumo"]
        OE_OUT["organization.output\nexchange externo"]
        CI_EX["client.input\nHeaders exchange"]
        CQ["client-input.main\nQuorum queue"]
        HANDLER["OrganizationEventHandler\nDeleteOrganization\n→ DeleteOrganizationClientsService"]
    end

    CA_PUB -->|publica ClientEvent| CE_OUT
    CE_OUT -.->|lido por organization-api| OA_NOTE["organization-api\nlink/unlink"]

    OE_OUT -->|bind x-match=all\nevent_type=OrganizationEvent| CI_EX
    CI_EX --> CQ
    CQ --> HANDLER
```
