# Visão Geral dos Serviços (C4 nível containers)

```mermaid
graph TB
    subgraph Client["HTTP Clients"]
        HTTP["REST Clients"]
    end

    subgraph Services["Microserviços (apps/)"]
        OA["organization-api\n(porta 8080)"]
        CA["client-api\n(porta 8081)"]
        SA["supplier-api\n(porta 8082)"]
        PA["product-api\n(porta 8083)"]
    end

    subgraph Infra["Infraestrutura"]
        PG[("PostgreSQL\n(schemas por tenant)")]
        RMQ[["RabbitMQ\n(exchanges Headers)"]]
    end

    subgraph Crates["Bibliotecas compartilhadas (crates/)"]
        SHARED["shared\n(entidades, erros, traits)"]
        MESSAGING["messaging\n(publisher / consumer registry)"]
        DATABASE["database\n(ConnectionExecutor / UnitOfWork)"]
        CONTRACTS["contracts/*\n(event schemas AMQP)"]
    end

    HTTP -->|REST / JSON| OA
    HTTP -->|REST / JSON| CA
    HTTP -->|REST / JSON| SA
    HTTP -->|REST / JSON| PA

    OA -->|sqlx| PG
    CA -->|sqlx| PG
    SA -->|sqlx| PG
    PA -->|sqlx| PG

    OA -->|publica OrganizationEvent| RMQ
    CA -->|publica ClientEvent| RMQ
    SA -->|publica SupplierEvent| RMQ
    PA -->|publica ProductEvent| RMQ

    RMQ -->|consome ClientEvent\nSupplierEvent\nProductEvent| OA
    RMQ -->|consome OrganizationEvent| CA
    RMQ -->|consome OrganizationEvent| SA
    RMQ -->|consome OrganizationEvent| PA

    OA -.->|usa| SHARED
    CA -.->|usa| SHARED
    SA -.->|usa| SHARED
    PA -.->|usa| SHARED
    OA -.->|usa| MESSAGING
    CA -.->|usa| MESSAGING
    OA -.->|usa| DATABASE
    CA -.->|usa| DATABASE
    OA -.->|usa| CONTRACTS
    CA -.->|usa| CONTRACTS
```
