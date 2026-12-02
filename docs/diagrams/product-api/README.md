# product-api — Diagramas

> **Diferença chave:** `Product` não possui `Address`. O pipeline de criação e atualização
> não tem o estado `AddressValidated`, e `ProductPersistence` não usa `AddressRepository`.

| Arquivo | Diagrama |
|---|---|
| [01-domain-entities.md](01-domain-entities.md) | Entidades: Product (description, sku, price — sem Address), ProductRepository |
| [02-hexagonal-layers.md](02-hexagonal-layers.md) | Camadas: adapters, application, domain, infrastructure (sem AddressRepository) |
| [03-usecase-pipelines.md](03-usecase-pipelines.md) | Pipelines: Create, Update, Delete, GetById, Find, DeleteOrganizationProducts, Consumer |
| [04-repository.md](04-repository.md) | ProductRepository, ProductPersistence, ConnectionExecutor |
| [05-http-routes.md](05-http-routes.md) | Rotas HTTP por tenant |
| [06-amqp.md](06-amqp.md) | Publica ProductEvent; consome OrganizationEvent (DeleteOrganization) |
