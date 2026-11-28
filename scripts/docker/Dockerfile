# Builder for Linux and Windows (cross, x86_64-pc-windows-gnu) binaries.
# Used by scripts/build.sh, the UI (client/dist) is built on the host.
FROM rust:1-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
        lld pkg-config make gcc g++ libssl-dev libasound2-dev libwebkit2gtk-4.1-dev \
        mingw-w64 nsis \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-pc-windows-gnu

# mingw headers are lowercase, tinyfiledialogs includes the Windows SDK casing
RUN ln -s shellscalingapi.h /usr/x86_64-w64-mingw32/include/ShellScalingApi.h

# Repository is mounted here
WORKDIR /src
