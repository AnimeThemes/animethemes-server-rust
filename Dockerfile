FROM lukemathwalker/cargo-chef:latest-rust-1.100.0-trixie AS chef

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        pkg-config \
        libssl-dev \
        git \
    && rm -rf /var/lib/apt/lists/*

FROM chef AS planner

COPY . .

RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

# Build dependencies - this is the caching Docker layer!
RUN cargo chef cook --release --recipe-path recipe.json

# Build application
COPY . .

RUN cargo build --release --locked --bin animethemes-server-rs

FROM mysql:8.0.36 AS mysql-client

RUN mkdir -p /dump-client/lib \
    && cp -L /lib64/libssl.so.1.1 /lib64/libcrypto.so.1.1 /dump-client/lib/

# We do not need the Rust toolchain to run the binary!
FROM debian:trixie-slim AS runtime

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3t64 \
        libstdc++6 \
        zlib1g \
        ffmpeg \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder \
    /app/target/release/animethemes-server-rs \
    /usr/local/bin/animethemes-server-rs
COPY --from=mysql-client /usr/bin/mysqldump /usr/local/bin/mysqldump
COPY --from=mysql-client /dump-client/lib/ /usr/local/lib/

RUN ldconfig

ENTRYPOINT ["animethemes-server-rs"]

CMD []
