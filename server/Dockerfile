FROM rust:1.83-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build -p server --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/sovereign-node /usr/local/bin/sovereign-node
COPY server/config/default.toml /etc/sovereign/config.toml
ENV SOVEREIGN_DATA_DIR=/var/lib/sovereignchat
EXPOSE 8443 8444
CMD ["sovereign-node", "/etc/sovereign/config.toml"]
