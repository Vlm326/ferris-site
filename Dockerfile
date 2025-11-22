# === 1. Сборка ===
FROM rust:1.82 AS builder

WORKDIR /app

# Манифесты
COPY Cargo.toml Cargo.lock ./

# Исходники и статика
COPY src ./src
COPY static ./static

# Сборка (можно временно без --release, если хочешь быстрее)
RUN cargo build --release

# === 2. Рантайм ===
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Бинарник и статика
COPY --from=builder /app/target/release/ferris-site .
COPY --from=builder /app/static ./static

EXPOSE 3000

CMD ["./ferris-site"]

