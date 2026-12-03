# supplier-api — Topologia AMQP

```mermaid
graph TD
    subgraph Publish["Publicação"]
        SA_PUB["supplier-api\npublica SupplierEvent\nAddSupplier / DeleteSupplier"]
    end

    subgraph SupplierOut["supplier.output (Headers exchange)"]
        SE_OUT["supplier.output"]
    end

    subgraph Consume["Consumo"]
        OE_OUT["organization.output\nexchange externo"]
        SI_EX["supplier.input\nHeaders exchange"]
        SQ["supplier-input.main\nQuorum queue"]
        HANDLER["OrganizationEventHandler\nDeleteOrganization\n→ DeleteOrganizationSuppliersService"]
    end

    SA_PUB -->|publica SupplierEvent| SE_OUT
    SE_OUT -.->|lido por organization-api| OA_NOTE["organization-api\nlink/unlink"]

    OE_OUT -->|bind x-match=all\nevent_type=OrganizationEvent| SI_EX
    SI_EX --> SQ
    SQ --> HANDLER
```
