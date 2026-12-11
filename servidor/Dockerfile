# syntax=docker/dockerfile:1

FROM rust:1-slim-bookworm AS constructor

WORKDIR /app

# Dependencias mínimas para compilar SQLite embebido (libsqlite3-sys) y TLS si aplica
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./

# Aislar miembros y dependencias exclusivas de escritorio para compilar solo el servidor VPS
RUN sed -i '/"aplicaciones\//d' Cargo.toml \
    && sed -i '/^reqwest /d; /^base64 /d' Cargo.toml

COPY compartido ./compartido
COPY servidor ./servidor

RUN cargo build --release -p nexo-servidor

FROM debian:bookworm-slim AS ejecucion

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --system --uid 10001 --create-home nexo \
    && mkdir -p /datos/adjuntos \
    && chown -R nexo:nexo /datos

COPY --from=constructor /app/target/release/nexo-servidor /usr/local/bin/nexo-servidor

ENV NEXO_HOST=0.0.0.0 \
    NEXO_PUERTO=4810 \
    NEXO_RUTA_BD=/datos/nexo_vps.db \
    NEXO_RUTA_ADJUNTOS=/datos/adjuntos \
    RUST_LOG=nexo_servidor=info,tower_http=info

USER nexo

EXPOSE 4810

VOLUME ["/datos"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:4810/api/salud || exit 1

ENTRYPOINT ["/usr/local/bin/nexo-servidor"]
