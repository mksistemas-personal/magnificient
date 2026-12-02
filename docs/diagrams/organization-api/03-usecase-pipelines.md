# organization-api — Pipelines de Use Case

## AddOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nnome, documento, criador\ngera OrganizationId| B([OrganizationValidated])
    B -->|.validate_address\nAddress opcional| C([AddressValidated])
    C -->|.build\ncria struct Organization| D([Built])
    D -->|.save persistence\nretorna Organization| E([OK])
```

## UpdateOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid, nome, updated_by| B([Validated])
    B -->|.load persistence\nbusca por id| C([Loaded])
    C -->|.change\nmuta nome e endereço| D([Changed])
    D -->|.save persistence\nretorna Organization| E([OK])
```

## DeleteOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\norganization_id e updated_by| B([Validated])
    B -->|.check_links persistence\nse links existirem retorna NotAllowed| C([LinksChecked])
    C -->|.delete persistence\nsoft-delete deleted=TRUE| D([OK])
```

## GetOrganizationById

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid válido| B([Validated])
    B -->|.find persistence\nretorna Organization| C([OK])
```

## FindAllOrganizations

```mermaid
flowchart LR
    A([Initial]) -->|.validate\npaginação e filtros| B([Validated])
    B -->|.find persistence\nretorna Page de Organization| C([OK])
```

## LinkClientOrganization / LinkSupplierOrganization / LinkProductOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\norg_id, entity_id, created_by| B([Validated])
    B -->|.link persistence\ninsere OrganizationLink| C([OK])
```

## UnlinkClientOrganization / UnlinkSupplierOrganization / UnlinkProductOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nentity_id e entity_type| B([Validated])
    B -->|.unlink persistence\nremove OrganizationLink| C([OK])
```

## Consumer — ClientEvent Add

```mermaid
flowchart LR
    A([Initial]) -->|.validate_event\nevent_type == AddClient| B([EventValidated])
    B -->|.resolve_tenant app_state\nbusca schema do tenant| C([TenantResolved])
    C -->|.parse_client_and_organization_id\nconverte Strings em TSID| D([IdsParsed])
    D -->|.link_client_organization\ninsere OrganizationLink CLIENT| E([OK])
```

## Consumer — ClientEvent Delete

```mermaid
flowchart LR
    A([Initial]) -->|.validate_delete_event\nevent_type == DeleteClient| B([EventValidated])
    B -->|.resolve_tenant app_state| C([TenantResolved])
    C -->|.parse_client_and_organization_id| D([IdsParsed])
    D -->|.unlink_client_organization\nremove OrganizationLink CLIENT| E([OK])
```
