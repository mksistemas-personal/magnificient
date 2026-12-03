# client-api — Diagramas

| Arquivo | Diagrama |
|---|---|
| [01-domain-entities.md](01-domain-entities.md) | Entidades: Client, Address, ClientRepository |
| [02-hexagonal-layers.md](02-hexagonal-layers.md) | Camadas: adapters, application, domain, infrastructure |
| [03-usecase-pipelines.md](03-usecase-pipelines.md) | Pipelines: Create, Update, Delete, GetById, Find, DeleteOrganizationClients, Consumer |
| [04-repository.md](04-repository.md) | ClientRepository, ClientPersistence, ConnectionExecutor |
| [05-http-routes.md](05-http-routes.md) | Rotas HTTP por tenant |
| [06-amqp.md](06-amqp.md) | Publica ClientEvent; consome OrganizationEvent (DeleteOrganization) |
