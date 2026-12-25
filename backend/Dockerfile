# syntax=docker/dockerfile:1
# rustup installs the exact version from rust-toolchain.toml.
FROM rust:1-slim-trixie AS build
WORKDIR /app
COPY rust-toolchain.toml ./
RUN rustup toolchain install
COPY . .
# Queries are checked against the committed data in .sqlx, because no database is available here.
ENV SQLX_OFFLINE=true
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p api && cp target/release/api /usr/local/bin/api

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /usr/local/bin/api /usr/local/bin/api
ENTRYPOINT ["/usr/local/bin/api"]
