# Pipeline de Use Case — Padrão Typestate (Context\<State, Data\>)

Cada use case segue um pipeline de estados em tempo de compilação.
Chamar um passo fora de ordem é um erro de compilação.

---

## AddOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nvalida nome, doc, criador\ngera OrganizationId| B([OrganizationValidated])
    B -->|.validate_address\nvalida Address opcional| C([AddressValidated])
    C -->|.build\ncria struct Organization| D([Built])
    D -->|.save persistence\nretorna Organization| E([OK])
```

---

## DeleteOrganization

```mermaid
flowchart LR
    A([Initial]) -->|.validate\nvalida organization_id e updated_by| B([Validated])
    B -->|.check_links persistence\nse links existirem retorna erro NotAllowed| C([LinksChecked])
    C -->|.delete persistence\nsoft-delete deleted = TRUE| D([OK])
```

---

## Consumer — ClientEvent Add

```mermaid
flowchart LR
    A([Initial]) -->|.validate_event\nverifica event_type == AddClient| B([EventValidated])
    B -->|.resolve_tenant app_state\nbusca schema do tenant| C([TenantResolved])
    C -->|.parse_client_and_organization_id\nconverte Strings em TSID| D([IdsParsed])
    D -->|.link_client_organization\ninsere OrganizationLink| E([OK])
```

