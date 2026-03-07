# ============================================
# Global build arguments (доступны во всех stages)
# ============================================
ARG PROJECT_NAME=xbot
ARG BINARY_NAME=xbot

# ============================================
# Builder stage
# ============================================
FROM --platform=$BUILDPLATFORM rust:1.91.1-slim AS builder

# Аргументы для cross-compilation
ARG TARGETPLATFORM
ARG BUILDPLATFORM
ARG PROJECT_NAME
ARG BINARY_NAME

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    musl-tools \
    build-essential \
    perl \
    make \
    gcc-aarch64-linux-gnu \
    && rm -rf /var/lib/apt/lists/*

# Добавляем оба musl targets
RUN rustup target add x86_64-unknown-linux-musl && \
    rustup target add aarch64-unknown-linux-musl

# Копируем манифесты
COPY Cargo.toml Cargo.lock ./

# Dummy проект
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Определяем Rust target по Docker platform
RUN case "$TARGETPLATFORM" in \
      "linux/amd64") echo "x86_64-unknown-linux-musl" > /tmp/rust-target ;; \
      "linux/arm64") echo "aarch64-unknown-linux-musl" > /tmp/rust-target ;; \
      *) echo "Unsupported platform: $TARGETPLATFORM" && exit 1 ;; \
    esac

# Собираем зависимости для целевой платформы
RUN export RUST_TARGET=$(cat /tmp/rust-target) && \
    cargo fetch && \
    cargo build --release --target $RUST_TARGET

# Удаляем dummy
RUN export RUST_TARGET=$(cat /tmp/rust-target) && \
    rm -rf src \
    target/$RUST_TARGET/release/deps/${PROJECT_NAME}* \
    target/$RUST_TARGET/release/${PROJECT_NAME}

# Копируем реальный код
COPY src ./src

# Финальная сборка
RUN export RUST_TARGET=$(cat /tmp/rust-target) && \
    cargo build --release --target $RUST_TARGET && \
    strip target/$RUST_TARGET/release/${BINARY_NAME} && \
    mkdir -p /output && \
    cp target/$RUST_TARGET/release/${BINARY_NAME} /output/app

# ============================================
# Runtime stage (Alpine)
# ============================================
FROM alpine:latest

ARG PROJECT_NAME
ARG BINARY_NAME

WORKDIR /app

RUN apk add --no-cache ca-certificates tzdata && \
    adduser -D -u 1000 botuser && \
    chown -R botuser:botuser /app

COPY --from=builder --chown=botuser:botuser /output/app /app/app

USER botuser

ENV RUST_LOG=info
ENV TZ=Europe/Moscow

CMD ["./app"]
