# Rust の版は rust-toolchain.toml と揃える。
FROM rust:1.100.1-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY migrations migrations
COPY src src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/weather-shift /usr/local/bin/

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
COPY --from=build /usr/local/bin/weather-shift /usr/local/bin/
ENV BIND_ADDRESS=0.0.0.0:8080
EXPOSE 8080
USER nobody
CMD ["weather-shift"]
