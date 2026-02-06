FROM rust:1.83-slim as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY server ./server

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    git \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

RUN useradd -m -u 1000 appuser

COPY --from=builder /app/target/release/server /app/server
COPY public ./public

RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 4000

ENV PROJECTS_ROOT=/data/projects

CMD ["/app/server"]
