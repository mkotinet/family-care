FROM rust:1-slim AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN (while true; do echo "[build heartbeat]"; sleep 15; done) & \
    HB=$!; \
    cargo test --release && cargo build --release; \
    RC=$?; kill $HB 2>/dev/null || true; exit $RC

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl tzdata libsqlite3-0 libssl3 \
    && ln -snf /usr/share/zoneinfo/Asia/Seoul /etc/localtime \
    && echo "Asia/Seoul" > /etc/timezone \
    && rm -rf /var/lib/apt/lists/*
ENV TZ=Asia/Seoul
WORKDIR /app
COPY --from=build /app/target/release/family-loc-core /usr/local/bin/family-loc-core
EXPOSE 8091
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD curl -fs http://localhost:8091/loc/healthz || exit 1
CMD ["family-loc-core"]
