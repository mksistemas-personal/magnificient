# Diagramas da Arquitetura — Magnificient

## Diagramas por serviço

| Pasta | Serviço |
|---|---|
| [organization-api/](organization-api/) | API central — gerencia Organization e vínculos com Client, Supplier e Product |
| [client-api/](client-api/) | API de clientes — CRUD + cascade delete via evento |
| [supplier-api/](supplier-api/) | API de fornecedores — CRUD + cascade delete via evento |
| [product-api/](product-api/) | API de produtos — CRUD + cascade delete via evento (sem Address) |

## Diagramas transversais (todos os serviços)

| Arquivo | Diagrama |
|---|---|
| [01-services-overview.md](01-services-overview.md) | Visão geral dos 4 serviços, banco e mensageria (C4 containers) |
| [02-domain-entities.md](02-domain-entities.md) | Todas as entidades de domínio comparadas |
| [03-hexagonal-layers.md](03-hexagonal-layers.md) | Padrão de camadas hexagonais compartilhado |
| [04-usecase-typestate-pipeline.md](04-usecase-typestate-pipeline.md) | Padrão Typestate Context State Data |
| [05-amqp-topology.md](05-amqp-topology.md) | Topologia completa de exchanges, queues e bindings |
| [06-client-org-link-flow.md](06-client-org-link-flow.md) | Fluxo de vínculo Client Organization via eventos |
| [07-cascade-delete-flow.md](07-cascade-delete-flow.md) | Fluxo de deleção em cascata |
| [08-repository-persistence.md](08-repository-persistence.md) | Repositório e Persistence Facade do organization-api |
| [09-multitenancy.md](09-multitenancy.md) | Roteamento por schema Postgres para multi-tenancy |
| [10-messaging-infrastructure.md](10-messaging-infrastructure.md) | Infraestrutura de mensagens MessageConsumerRegistry |

## Diferenças relevantes entre os serviços

| Aspecto | organization-api | client-api | supplier-api | product-api |
|---|---|---|---|---|
| Entidade | Organization | Client | Supplier | Product |
| Campos únicos | document, OrganizationLink | nickname, second_address | nickname, second_address | description, sku, price |
| Possui Address | Sim | Sim (second_address) | Sim (second_address) | **Não** |
| AddressRepository | Sim | Sim | Sim | **Não** |
| Publica evento | OrganizationEvent | ClientEvent | SupplierEvent | ProductEvent |
| Consome evento | ClientEvent, SupplierEvent, ProductEvent | OrganizationEvent | OrganizationEvent | OrganizationEvent |
| Reação ao consumo | Link / Unlink entidade | Delete cascade clientes | Delete cascade fornecedores | Delete cascade produtos |
| Rotas tenant | /api/v1/{tenant}/organizations | /api/v1/{tenant}/clients | /api/v1/{tenant}/suppliers | /api/v1/{tenant}/products |
| Auth | Keycloak (rotas protegidas) | Sem auth explícita | Sem auth explícita | Sem auth explícita |
| Link/Unlink use cases | Sim (6 services) | Não | Não | Não |
