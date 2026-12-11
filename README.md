# Meu Sistema

Estrutura de microsserviços e bibliotecas compartilhadas em Rust.

## Estrutura do Projeto

- `apps/`: Aplicações e APIs executáveis
  - `organization-api`: API de Organização
  - `client-api`: API de Cliente
  - `producer-api`: API de Produtor
- `crates/`: Bibliotecas compartilhadas
  - `shared`: Entidades, tipos e erros compartilhados
  - `database`: Módulo de acesso ao banco de dados
  - `messaging`: Módulo de mensageria
- `deploy/`: Arquivos de deploy
  - `docker/`: Configurações e Dockerfiles
  - `kubernetes/`: Manifestos Kubernetes
- `docs/`: Documentação
  - `architecture/`: Documentação de arquitetura
  - `api/`: Documentação e especificações de APIs

## Subindo localmente

Requer apenas Docker. Sobe Postgres, RabbitMQ, Keycloak (com o realm de `deploy/keycloak/`) e as 4 APIs:

```bash
docker compose up -d --build
# se a 5432 já estiver ocupada: POSTGRES_HOST_PORT=5433 docker compose up -d --build
```

| Serviço | Endereço |
|---|---|
| organization-api | http://localhost:8181 |
| client-api | http://localhost:8182 |
| supplier-api | http://localhost:8183 |
| product-api | http://localhost:8184 |
| RabbitMQ (admin / admin@123) | http://localhost:15672 |
| Keycloak (admin / admin) | http://localhost:9090 |

O tenant `demo` já vem registrado (`deploy/docker/local/init.sql`); os serviços criam o schema `tenant_demo` no boot.

A organization-api exige token. Exemplo:

```bash
TOKEN=$(curl -s http://localhost:9090/realms/magnificient/protocol/openid-connect/token \
  -d grant_type=client_credentials \
  -d client_id=organization-api-client \
  -d client_secret=local-dev-secret-change-me | jq -r .access_token)

curl -X POST http://localhost:8181/api/v1/demo/organizations \
  -H "Authorization: Bearer $TOKEN" -H 'Content-Type: application/json' \
  -d '{"name":"Org Teste","document_value":"17920444000148","document_type":"CNPJ"}'
```

Para derrubar e limpar os dados: `docker compose down -v`.
