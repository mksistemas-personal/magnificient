# supplier-api — Rotas HTTP

```mermaid
graph LR
    subgraph Public["Rotas públicas"]
        R1["GET /health"]
        R2["GET /api/v1/health"]
    end

    subgraph Tenant["Rotas por tenant"]
        R3["POST   /api/v1/{tenant}/suppliers"]
        R4["GET    /api/v1/{tenant}/suppliers"]
        R5["GET    /api/v1/{tenant}/suppliers/{id}"]
        R6["PUT    /api/v1/{tenant}/suppliers/{id}"]
        R7["DELETE /api/v1/{tenant}/suppliers/{id}"]
    end

    subgraph Handlers["Handlers"]
        H1["create_supplier"]
        H2["find_suppliers"]
        H3["get_supplier"]
        H4["update_supplier"]
        H5["delete_supplier"]
    end

    R3 --> H1
    R4 --> H2
    R5 --> H3
    R6 --> H4
    R7 --> H5
```
