# Plan stage
FROM lukemathwalker/cargo-chef:latest-rust-1.75.0 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-json recipe.json

# Build stage
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching Docker layer!
RUN cargo chef cook --release --recipe-json recipe.json
# Build application
COPY . .
RUN cargo build --release --bin product_grade_axum

# Run stage
FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/product_grade_axum /usr/local/bin
COPY --from=builder /app/migrations /app/migrations
COPY .env.example /app/.env
ENTRYPOINT ["/usr/local/bin/product_grade_axum"]
