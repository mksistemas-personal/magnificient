# product-api — Pipelines de Use Case

> **Diferença em relação a client-api e supplier-api:** sem estado `AddressValidated` nos pipelines
> de criação e atualização, pois `Product` não possui endereço.

## CreateProduct

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nnome, created_by, organization_id| B([ProductValidated])
    B -->|.build\ncria Product com create_tsid| C([Built])
    C -->|.save persistence\nretorna Product| D([OK])
```

## UpdateProduct

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid, nome, organization_id, updated_by| B([ProductValidated])
    B -->|.load persistence\nbusca Product por id| C([Loaded])
    C -->|.change\nchama product.update| D([Changed])
    D -->|.save persistence\nretorna Product| E([OK])
```

## DeleteProduct

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid e updated_by| B([Validated])
    B -->|.delete persistence\nsoft-delete deleted=TRUE| C([OK])
```

## GetProductById

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid válido| B([Validated])
    B -->|.find persistence\nretorna Product| C([OK])
```

## FindProducts

```mermaid
flowchart LR
    A([Initial]) -->|.validate\npaginação, name, organization_id| B([Validated])
    B -->|.find persistence\nretorna Page de Product| C([OK])
```

## DeleteOrganizationProducts — Cascade Delete

```mermaid
flowchart TD
    A([Início]) --> B[find_page organization_id\nlimit 20 offset 0]
    B --> C{page vazio?}
    C -->|sim| D([OK])
    C -->|não| E[delete cada product da página]
    E --> B
```

## Consumer — OrganizationEvent DeleteOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate_event\nevent_type == DeleteOrganization| B([EventValidated])
    B -->|.resolve_tenant app_state\nbusca schema do tenant| C([TenantResolved])
    C -->|.parse_organization_id\nconverte event.id em OrganizationId| D([OrganizationIdParsed])
    D -->|.delete_organization_products\nDeleteOrganizationProductsService| E([OK])
```
