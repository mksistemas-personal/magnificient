# product-api — Rotas HTTP

```mermaid
graph LR
    subgraph Public["Rotas públicas"]
        R1["GET /health"]
        R2["GET /api/v1/health"]
    end

    subgraph Tenant["Rotas por tenant"]
        R3["POST   /api/v1/{tenant}/products"]
        R4["GET    /api/v1/{tenant}/products"]
        R5["GET    /api/v1/{tenant}/products/{id}"]
        R6["PUT    /api/v1/{tenant}/products/{id}"]
        R7["DELETE /api/v1/{tenant}/products/{id}"]
    end

    subgraph Handlers["Handlers"]
        H1["create_product"]
        H2["find_products"]
        H3["get_product"]
        H4["update_product"]
        H5["delete_product"]
    end

    R3 --> H1
    R4 --> H2
    R5 --> H3
    R6 --> H4
    R7 --> H5
```
