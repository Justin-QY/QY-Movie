# syntax=docker/dockerfile:1
# Build context: repository root
#   docker build -f web/Dockerfile -t qy-movie-web .
#   docker build -f web/Dockerfile -t qy-movie-web .

FROM rust:1-bookworm AS build
WORKDIR /src
COPY web/Cargo.toml web/Cargo.lock ./web/
COPY web/src ./web/src
COPY web/ui ./web/ui
COPY web/assets ./web/assets
RUN cargo build --release --manifest-path web/Cargo.toml

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/web/target/release/qy-movie-server /app/qy-movie-server
ENV QY_HOST=0.0.0.0 \
    QY_PORT=8090 \
    QY_DATA_DIR=/data
EXPOSE 8090
VOLUME ["/data"]
ENTRYPOINT ["/app/qy-movie-server"]
