# Builder for Linux (Ubuntu 24.04, glibc 2.39) and Windows (x86_64-pc-windows-msvc via cargo-xwin).
# Used by scripts/build.sh, the UI (client/dist) is built on the host.
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    XWIN_CACHE_DIR=/usr/local/xwin-cache \
    PATH=/usr/local/cargo/bin:$PATH

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates curl git pkg-config make gcc g++ clang lld llvm \
        libssl-dev libasound2-dev libwebkit2gtk-4.1-dev nsis \
    && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --profile minimal --default-toolchain stable \
    && rustup target add x86_64-pc-windows-msvc

RUN curl -fsSL https://github.com/rust-cross/cargo-xwin/releases/download/v0.24.2/cargo-xwin-v0.24.2.x86_64-unknown-linux-musl.tar.gz \
        | tar -xz -C /usr/local/cargo/bin

# Repository is mounted here
WORKDIR /src
