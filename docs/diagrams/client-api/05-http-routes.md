# client-api — Rotas HTTP

```mermaid
graph LR
    subgraph Public["Rotas públicas"]
        R1["GET /health"]
        R2["GET /api/v1/health"]
    end

    subgraph Tenant["Rotas por tenant"]
        R3["POST   /api/v1/{tenant}/clients"]
        R4["GET    /api/v1/{tenant}/clients"]
        R5["GET    /api/v1/{tenant}/clients/{id}"]
        R6["PUT    /api/v1/{tenant}/clients/{id}"]
        R7["DELETE /api/v1/{tenant}/clients/{id}"]
    end

    subgraph Handlers["Handlers"]
        H1["create_client"]
        H2["find_clients"]
        H3["get_client"]
        H4["update_client"]
        H5["delete_client"]
    end

    R3 --> H1
    R4 --> H2
    R5 --> H3
    R6 --> H4
    R7 --> H5
```
