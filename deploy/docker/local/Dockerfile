# Imagem única com os 4 serviços, usada pelo docker-compose.yml da raiz.
# Compilar tudo junto reaproveita a compilação dos crates compartilhados.
FROM rust:1.94 AS builder
WORKDIR /workspace
COPY Cargo.toml Cargo.lock ./
COPY apps ./apps
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/workspace/target \
    cargo build --release -p organizacao-api -p cliente-api -p supplier-api -p product-api \
    && mkdir -p /out \
    && cp target/release/organizacao-api target/release/cliente-api \
          target/release/supplier-api target/release/product-api /out/

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
# Os serviços leem cfg/default.toml relativo a /workspace (mesmo caminho do build)
WORKDIR /workspace
COPY --from=builder /out/ /usr/local/bin/
COPY apps/organization-api/cfg apps/organization-api/cfg
COPY apps/client-api/cfg apps/client-api/cfg
COPY apps/supplier-api/cfg apps/supplier-api/cfg
COPY apps/product-api/cfg apps/product-api/cfg
