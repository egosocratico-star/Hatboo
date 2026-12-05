# syntax=docker/dockerfile:1.7
# Hatboo CLI / ACP server image.
#
#   docker build -t hatboo .
#   docker run --rm -it -v hatboo-config:/home/hatboo/.config/hatboo hatboo
#
# The image builds the "lean" feature set (no local inference, voice or bundled
# MCP servers) plus ACP over HTTP, which keeps it buildable in a container.

FROM rust:1.99-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    cmake \
    pkg-config \
    libssl-dev \
    libdbus-1-dev \
    libclang-dev \
    protobuf-compiler \
    libprotobuf-dev \
    ca-certificates \
    git \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build
COPY . .

ENV CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse
RUN cargo build --release --locked -p hatboo-cli --bin hatboo \
      --no-default-features --features "lean,acp-http"

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libdbus-1-3 \
    libgomp1 \
    libxcb1 \
    curl \
    git \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 -s /bin/bash hatboo

COPY --from=builder /build/target/release/hatboo /usr/local/bin/hatboo

ENV PATH="/usr/local/bin:${PATH}" \
    HOME="/home/hatboo" \
    HATBOO_DISABLE_KEYRING=1

USER hatboo
WORKDIR /home/hatboo

ENTRYPOINT ["hatboo"]
CMD ["--help"]

LABEL org.opencontainers.image.title="Hatboo" \
      org.opencontainers.image.description="Private, local-first AI coding agent CLI" \
      org.opencontainers.image.vendor="Hatboo" \
      org.opencontainers.image.source="https://github.com/egosocratico-star/Hatboo" \
      org.opencontainers.image.licenses="Apache-2.0"
