# supplier-api — Pipelines de Use Case

## CreateSupplier

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nnome, created_by, organization_id| B([SupplierValidated])
    B -->|.validate_address\nsecond_address opcional| C([AddressValidated])
    C -->|.build\ncria Supplier com create_tsid| D([Built])
    D -->|.save persistence\nretorna Supplier| E([OK])
```

## UpdateSupplier

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid, nome, organization_id, updated_by| B([SupplierValidated])
    B -->|.validate_address\nsecond_address opcional| C([AddressValidated])
    C -->|.load persistence\nbusca Supplier por id| D([Loaded])
    D -->|.change\nmerge endereço preservando id e audit\nchama supplier.update| E([Changed])
    E -->|.save persistence\nretorna Supplier| F([OK])
```

## DeleteSupplier

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid e updated_by| B([Validated])
    B -->|.delete persistence\nsoft-delete deleted=TRUE| C([OK])
```

## GetSupplierById

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nid válido| B([Validated])
    B -->|.find persistence\nretorna Supplier| C([OK])
```

## FindSuppliers

```mermaid
flowchart LR
    A([Initial]) -->|.validate\npaginação, name, organization_id| B([Validated])
    B -->|.find persistence\nretorna Page de Supplier| C([OK])
```

## DeleteOrganizationSuppliers — Cascade Delete

```mermaid
flowchart TD
    A([Início]) --> B[find_page organization_id\nlimit 20 offset 0]
    B --> C{page vazio?}
    C -->|sim| D([OK])
    C -->|não| E[delete cada supplier da página]
    E --> B
```

## Consumer — OrganizationEvent DeleteOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate_event\nevent_type == DeleteOrganization| B([EventValidated])
    B -->|.resolve_tenant app_state\nbusca schema do tenant| C([TenantResolved])
    C -->|.parse_organization_id\nconverte event.id em OrganizationId| D([OrganizationIdParsed])
    D -->|.delete_organization_suppliers\nDeleteOrganizationSuppliersService| E([OK])
```
