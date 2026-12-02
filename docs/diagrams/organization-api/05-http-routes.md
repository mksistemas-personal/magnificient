# organization-api — Rotas HTTP

```mermaid
graph LR
    subgraph Public["Rotas públicas"]
        R1["GET /health"]
        R2["GET /api/v1/health"]
    end

    subgraph Protected["Rotas protegidas (KeycloakAuthLayer)"]
        R3["POST   /api/v1/organizations"]
        R4["GET    /api/v1/organizations"]
        R5["GET    /api/v1/organizations/{id}"]
        R6["PUT    /api/v1/organizations/{id}"]
        R7["DELETE /api/v1/organizations/{id}"]
        R8["POST   /api/v1/{tenant}/organizations"]
        R9["GET    /api/v1/{tenant}/organizations"]
        R10["GET    /api/v1/{tenant}/organizations/{id}"]
        R11["PUT    /api/v1/{tenant}/organizations/{id}"]
        R12["DELETE /api/v1/{tenant}/organizations/{id}"]
    end

    subgraph Handlers["Handlers"]
        H1["create_organization"]
        H2["get_all_organizations"]
        H3["get_by_id_organization"]
        H4["update_organization"]
        H5["delete_organization"]
        H6["create_organization_for_tenant"]
        H7["get_all_organizations_for_tenant"]
        H8["get_by_id_organization_for_tenant"]
        H9["update_organization_for_tenant"]
        H10["delete_organization_for_tenant"]
    end

    R3  --> H1
    R4  --> H2
    R5  --> H3
    R6  --> H4
    R7  --> H5
    R8  --> H6
    R9  --> H7
    R10 --> H8
    R11 --> H9
    R12 --> H10
```
