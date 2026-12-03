# product-api — Topologia AMQP

```mermaid
graph TD
    subgraph Publish["Publicação"]
        PA_PUB["product-api\npublica ProductEvent\nAddProduct / DeleteProduct"]
    end

    subgraph ProductOut["product.output (Headers exchange)"]
        PE_OUT["product.output"]
    end

    subgraph Consume["Consumo"]
        OE_OUT["organization.output\nexchange externo"]
        PI_EX["product.input\nHeaders exchange"]
        PQ["product-input.main\nQuorum queue"]
        HANDLER["OrganizationEventHandler\nDeleteOrganization\n→ DeleteOrganizationProductsService"]
    end

    PA_PUB -->|publica ProductEvent| PE_OUT
    PE_OUT -.->|lido por organization-api| OA_NOTE["organization-api\nlink/unlink"]

    OE_OUT -->|bind x-match=all\nevent_type=OrganizationEvent| PI_EX
    PI_EX --> PQ
    PQ --> HANDLER
```
