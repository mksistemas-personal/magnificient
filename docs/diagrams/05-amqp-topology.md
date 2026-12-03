# Topologia de Eventos AMQP (RabbitMQ)

```mermaid
graph LR
    subgraph Producers["Publicadores"]
        CA_PUB["client-api\npublica ClientEvent"]
        SA_PUB["supplier-api\npublica SupplierEvent"]
        PA_PUB["product-api\npublica ProductEvent"]
        OA_PUB["organization-api\npublica OrganizationEvent"]
    end

    subgraph Exchanges["Exchanges (Headers)"]
        CE["client.output\nexchange"]
        SE["supplier.output\nexchange"]
        PE["product.output\nexchange"]
        OE_OUT["organization.output\nexchange"]
        OE_IN["organization.input\nexchange"]
        CA_IN_EX["client.input\nexchange"]
        SA_IN_EX["supplier.input\nexchange"]
        PA_IN_EX["product.input\nexchange"]
    end

    subgraph Queues["Queues (Quorum)"]
        OQ["organization-input.main"]
        CQ["client-input.main"]
        SQ["supplier-input.main"]
        PQ["product-input.main"]
    end

    subgraph Consumers["Consumidores"]
        OA_CON["organization-api\nClientEventHandler\nSupplierEventHandler\nProductEventHandler"]
        CA_CON["client-api\nOrganizationEventHandler"]
        SA_CON["supplier-api\nOrganizationEventHandler"]
        PA_CON["product-api\nOrganizationEventHandler"]
    end

    CA_PUB -->|event_type=ClientEvent| CE
    SA_PUB -->|event_type=SupplierEvent| SE
    PA_PUB -->|event_type=ProductEvent| PE
    OA_PUB -->|event_type=OrganizationEvent| OE_OUT

    CE -->|bind x-match=all\nevent_type=ClientEvent| OE_IN
    SE -->|bind x-match=all\nevent_type=SupplierEvent| OE_IN
    PE -->|bind x-match=all\nevent_type=ProductEvent| OE_IN
    OE_OUT -->|bind| CA_IN_EX
    OE_OUT -->|bind| SA_IN_EX
    OE_OUT -->|bind| PA_IN_EX

    OE_IN --> OQ
    CA_IN_EX --> CQ
    SA_IN_EX --> SQ
    PA_IN_EX --> PQ

    OQ --> OA_CON
    CQ --> CA_CON
    SQ --> SA_CON
    PQ --> PA_CON
```
