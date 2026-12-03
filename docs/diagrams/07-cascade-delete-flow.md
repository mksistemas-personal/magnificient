# Fluxo de Deleção em Cascata (Organization → Clients)

```mermaid
sequenceDiagram
    actor Admin
    participant OA as organization-api
    participant OA_DB as organizations DB
    participant OE_OUT as organization.output exchange
    participant CA as client-api
    participant CA_DB as clients DB

    Admin->>OA: DELETE /api/v1/organizations/{id}
    OA->>OA: DeleteOrganizationService.execute()\n1. validate()\n2. check_links(persistence)\n   ↳ se links existirem → 409 NotAllowed
    OA->>OA_DB: UPDATE organizations SET deleted=TRUE WHERE id=?
    OA->>OA: publica OrganizationEvent{DeleteOrganization, org_id}
    OA-->>Admin: 204 No Content

    OA->>OE_OUT: publish OrganizationEvent
    OE_OUT->>CA: entrega mensagem

    CA->>CA: OrganizationEventHandler.handler_delete_client_organization()\n validate → resolve_tenant → parse_org_id\n → delete_organization_clients
    loop enquanto page.content não está vazio
        CA->>CA_DB: SELECT * FROM clients WHERE organization_id=? LIMIT 20
        CA->>CA_DB: UPDATE clients SET deleted=TRUE (cada cliente)
    end

    Note over OA,CA_DB: supplier-api e product-api fazem o mesmo\npara seus próprios registros
```
