FROM rust:1.91.0 as builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release || true
COPY . .
RUN cargo build --release

FROM gcr.io/distroless/static
WORKDIR /app
COPY --from=builder /app/target/release/rs-api-service .
COPY .env /app/.env

EXPOSE 8080
CMD ["./rs-api-service"]