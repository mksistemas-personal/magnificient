# organization-api — Topologia AMQP

```mermaid
graph TD
    subgraph Publish["Publicação"]
        OA_PUB["organization-api\npublica OrganizationEvent\nAddOrganization / UpdateOrganization / DeleteOrganization"]
    end

    subgraph OrgOut["organization.output (Headers exchange)"]
        OE_OUT["organization.output"]
    end

    subgraph OrgIn["organization.input (Headers exchange)"]
        OE_IN["organization.input"]
        OQ["organization-input.main\nQuorum queue"]
    end

    subgraph ExtExchanges["Exchanges externos (bindings de entrada)"]
        CE["client.output"]
        SE["supplier.output"]
        PE["product.output"]
    end

    subgraph Consume["Consumidores desta queue"]
        HANDLER_C["ClientEventHandler\nAddClient → LinkClient\nDeleteClient → UnlinkClient"]
        HANDLER_S["SupplierEventHandler\nAddSupplier → LinkSupplier\nDeleteSupplier → UnlinkSupplier"]
        HANDLER_P["ProductEventHandler\nAddProduct → LinkProduct\nDeleteProduct → UnlinkProduct"]
    end

    OA_PUB -->|publica| OE_OUT

    CE -->|bind x-match=all\nevent_type=ClientEvent| OE_IN
    SE -->|bind x-match=all\nevent_type=SupplierEvent| OE_IN
    PE -->|bind x-match=all\nevent_type=ProductEvent| OE_IN

    OE_IN --> OQ

    OQ --> HANDLER_C
    OQ --> HANDLER_S
    OQ --> HANDLER_P
```
