# === 1. Сборочный образ ===
FROM rust:1.82 AS builder

WORKDIR /app

# Сначала только манифесты — чтобы кешировались зависимости
COPY Cargo.toml Cargo.lock ./

# Временно создаём пустой main, чтобы прогреть кеш
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Сборка "пустого" проекта (подкачаем зависимости)
RUN cargo build --release || true

# Теперь копируем нормальный код и статику
COPY src ./src
COPY static ./static

# Финальная сборка релизного бинарника
RUN cargo build --release

# === 2. Лёгкий рантайм образ ===
FROM debian:bookworm-slim

WORKDIR /app

# Минимум для TLS и т.п.
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Непривилегированный пользователь
RUN useradd -m appuser

# Кладём бинарник и статику из builder-стейджа
# ЗАМЕНИ `ferris-site` на имя твоего пакета, если оно другое
COPY --from=builder /app/target/release/ferris-site .
COPY --from=builder /app/static ./static

EXPOSE 3000

USER appuser

ENV RUST_LOG=info

CMD ["./ferris-site"]
