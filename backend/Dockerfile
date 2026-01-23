# ---- Build Stage ----
FROM rust:1.88-slim AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates pkg-config && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
RUN cargo build --release

# ---- Runtime Stage ----
FROM debian:stable-slim AS runtime
RUN useradd -m -u 10001 appuser && \
    apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/udm-management-backend /usr/local/bin/udm-management-backend

EXPOSE 8787
USER 10001
ENV RUST_LOG=info
ENV PORT=8787
ENV DB_PATH=/data/items.json

CMD ["/usr/local/bin/udm-management-backend"]
