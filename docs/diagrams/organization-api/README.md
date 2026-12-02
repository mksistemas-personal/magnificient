# organization-api — Diagramas

| Arquivo | Diagrama |
|---|---|
| [01-domain-entities.md](01-domain-entities.md) | Entidades: Organization, OrganizationLink, Document, Address |
| [02-hexagonal-layers.md](02-hexagonal-layers.md) | Camadas: adapters, application, domain, infrastructure |
| [03-usecase-pipelines.md](03-usecase-pipelines.md) | Pipelines: Add, Update, Delete, Get, FindAll, Link/Unlink, Consumers |
| [04-repository.md](04-repository.md) | OrganizationRepository, OrganizationPersistence, ConnectionExecutor |
| [05-http-routes.md](05-http-routes.md) | Rotas HTTP públicas e protegidas (com tenant) |
| [06-amqp.md](06-amqp.md) | Exchanges, queues e bindings — consome ClientEvent, SupplierEvent, ProductEvent |
