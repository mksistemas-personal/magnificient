# Multi-tenancy — Roteamento por Schema

```mermaid
flowchart TD
    REQ["POST /api/v1/{tenant}/organizations\nAuthorization: Bearer token"]
    AUTH["KeycloakAuthLayer\nvalida JWT"]
    HANDLER["organizations_controller::create_organization_for_tenant"]
    TENANT_LOOKUP["TenantRegistry.resolve(tenant)\nbusca schema no banco"]
    FORK{"schema encontrado?"}
    ERR["404 / 400"]
    SCOPED_STATE["AppState::for_tenant_schema(schema, tenant)\ncria UnitOfWork com SET search_path = schema"]
    USE_CASE["AddOrganizationService.execute(request)"]
    PERSISTENCE["OrganizationPersistence.save(org)\nexecutor.run(|conn| ...)\nconexão com search_path já setado"]
    DB[("PostgreSQL\nschema do tenant")]
    RESP["201 Created"]

    REQ --> AUTH --> HANDLER --> TENANT_LOOKUP --> FORK
    FORK -->|não| ERR
    FORK -->|sim| SCOPED_STATE --> USE_CASE --> PERSISTENCE --> DB --> RESP
```
