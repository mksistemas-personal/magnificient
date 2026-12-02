# Fluxo de Vínculo Client ↔ Organization (via eventos)

```mermaid
sequenceDiagram
    actor User
    participant CA as client-api
    participant CE as client.output exchange
    participant OE_IN as organization.input exchange
    participant OA as organization-api
    participant OA_DB as organizations DB

    User->>CA: POST /api/v1/clients (body com organization_id)
    CA->>CA: CreateClientService.execute()\nvalida, cria Client, persiste
    CA->>CA: publica ClientEvent{AddClient, client_id, org_id, tenant}
    CA-->>User: 201 Created { client }

    CA->>CE: publish ClientEvent (headers: event_type=ClientEvent)
    CE->>OE_IN: exchange bind (event_type filter)
    OE_IN->>OA: entrega mensagem

    OA->>OA: ClientEventHandler.handle_add_client()\n validate_event → resolve_tenant\n → parse_ids → link_client_organization
    OA->>OA_DB: INSERT INTO organization_links\n(org_id, client_id, CLIENT)

    Note over User,OA_DB: Deleção: mesmo fluxo com DeleteClient event\n→ DELETE FROM organization_links WHERE entity_id = client_id
```
