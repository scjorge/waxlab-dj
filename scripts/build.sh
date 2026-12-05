#!/usr/bin/env bash
# Build WaxLabDJ executables into ./build/<platform>
#
# Usage: scripts/build.sh [all | mac | windows | linux ...] [--version <ver>] [--skip-ui] [--publish]
#   all (default)        every platform
#   mac                  native macOS (.app + CLI), must run on a Mac
#   windows              Windows x86_64 (cross compiled to MSVC via cargo-xwin in Docker)
#   linux                Linux x86_64 (built in an Ubuntu 24.04 linux/amd64 Docker container)
#   -v, --version <ver>  override build version (e.g. --version 2.0.0)
#   --skip-ui            don't rebuild the client (only Rust changed)
#   -p, --publish        tag v<version>, push to GitHub, and publish GitHub Release
#
# Windows and Linux need Docker. The builder image (scripts/docker/Dockerfile) is built on first use.
#
# Kill worker
#pkill -f "waxlab-dj --transfer-worker"

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/build"
IMAGE="waxlabdj-builder:amd64"
PLATFORMS=()
SKIP_UI=0
PUBLISH=0
CUSTOM_VERSION=""
while [ $# -gt 0 ]; do
    case "$1" in
        all) PLATFORMS+=(mac windows linux) ;;
        mac|macos) PLATFORMS+=(mac) ;;
        windows|win) PLATFORMS+=(windows) ;;
        linux) PLATFORMS+=(linux) ;;
        --skip-ui) SKIP_UI=1 ;;
        -p|--publish) PUBLISH=1 ;;
        -v|--version)
            shift
            [ $# -eq 0 ] && { echo "Missing value for --version" >&2; exit 1; }
            CUSTOM_VERSION="$1"
            ;;
        --version=*)
            CUSTOM_VERSION="${1#*=}"
            ;;
        -h|--help) sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1 (use all, mac, windows, linux, --version, --skip-ui, --publish)" >&2; exit 1 ;;
    esac
    shift
done
[ ${#PLATFORMS[@]} -eq 0 ] && PLATFORMS=(mac windows linux)

[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
if [ -n "$CUSTOM_VERSION" ]; then
    VERSION="$CUSTOM_VERSION"
    for toml in "$ROOT/crates/waxlab-shared/Cargo.toml" "$ROOT/crates/waxlab-dj/Cargo.toml" "$ROOT/crates/waxlab-dj-cli/Cargo.toml"; do
        sed -i.bak -E "s/^version = \".*\"/version = \"$VERSION\"/" "$toml" && rm -f "$toml.bak"
    done
else
    VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/crates/waxlab-dj/Cargo.toml" | head -1)"
fi
echo "==> Version: $VERSION"

# UI is embedded into the binaries, so it's built once for all platforms
if [ "$SKIP_UI" = 0 ]; then
    echo "==> Building UI"
    (cd "$ROOT/client" && pnpm i && pnpm run build)
    # include_dir! doesn't track client/dist, force re-embedding
    touch "$ROOT/crates/waxlab-ui/src/lib.rs"
fi

build_mac() {
    if [ "$(uname)" != "Darwin" ]; then
        echo "==> Skipping mac, it can only be built on macOS" >&2
        return 1
    fi
    # Command Line Tools linker can't read SDKs newer than itself (eg. CLT 26 + SDK 27),
    # so pick the newest SDK that isn't newer than the CLT. Set SDKROOT yourself to override.
    local clt="/Library/Developer/CommandLineTools"
    if [ -z "${SDKROOT:-}" ] && [ "$(xcode-select -p)" = "$clt" ]; then
        local clt_major sdk_default sdk
        clt_major="$(pkgutil --pkg-info=com.apple.pkg.CLTools_Executables | awk '/^version/ {print $2}' | cut -d. -f1)"
        sdk_default="$(xcrun --show-sdk-version | cut -d. -f1)"
        if [ "$sdk_default" -gt "$clt_major" ]; then
            sdk="$(ls -d "$clt"/SDKs/MacOSX[0-9]*.[0-9]*.sdk | awk -v max="$clt_major" -F'MacOSX' '{ split($2, v, "."); if (v[1] + 0 <= max) print }' | sort -V | tail -1)"
            if [ -n "$sdk" ]; then
                export SDKROOT="$sdk"
                echo "==> SDK $sdk_default is newer than Command Line Tools $clt_major, using $SDKROOT"
            fi
        fi
    fi

    echo "==> Building mac ($(uname -m))"
    (cd "$ROOT" && cargo build --release)
    # Run from the crate for its bundle metadata, but use the workspace target dir
    (cd "$ROOT/crates/waxlab-dj" && CARGO_TARGET_DIR="$ROOT/target" cargo bundle --release)

    local dir="$OUT/mac"
    rm -rf "$dir" && mkdir -p "$dir"
    cp -R "$ROOT/target/release/bundle/osx/WaxLab DJ.app" "$dir/WaxLabDJ.app"
    chmod +x "$dir/WaxLabDJ.app/Contents/MacOS/waxlab-dj"
    cp "$ROOT/target/release/waxlab-dj-cli" "$dir/waxlab-dj-cli"
    (cd "$dir" && zip -qry "WaxLabDJ-$VERSION-mac-$(uname -m).zip" WaxLabDJ.app waxlab-dj-cli)
}

# Run command in the builder container (repo at /src, shared cargo cache)
docker_run() {
    if ! command -v docker > /dev/null || ! docker info > /dev/null 2>&1; then
        echo "Docker is not running, it's needed for Windows / Linux builds" >&2
        return 1
    fi
    docker build -q --platform linux/amd64 -t "$IMAGE" "$ROOT/scripts/docker" > /dev/null
    docker run --rm --platform linux/amd64 \
        -v "$ROOT":/src \
        -v onetagger-cargo-registry:/usr/local/cargo/registry \
        -v onetagger-cargo-git:/usr/local/cargo/git \
        -v waxlab-xwin-cache:/usr/local/xwin-cache \
        -v waxlab-ort-cache:/root/.cache/ort.pyke.io \
        -e XWIN_ARCH=x86_64 \
        -e CARGO_PROFILE_RELEASE_STRIP=symbols \
        "$IMAGE" "$@"
}

# Cargo in the builder container, every platform has its own target dir
docker_cargo() {
    local target_dir="$1"; shift
    docker_run env CARGO_TARGET_DIR="/src/target/$target_dir" cargo "$@"
}

build_windows() {
    echo "==> Building windows (x86_64, msvc via cargo-xwin)"
    docker_run bash -c '
        set -euo pipefail
        UM_LIB="/usr/local/xwin-cache/xwin/sdk/lib/um/x86_64"
        if [ ! -d "$UM_LIB" ]; then
            CARGO_TARGET_DIR="/src/target/docker-windows" cargo xwin check -p waxlab-shared --target x86_64-pc-windows-msvc
        fi
        ln -sf directml.lib "$UM_LIB/DirectML.lib"
        ln -sf pathcch.lib "$UM_LIB/PathCch.lib"
        CARGO_TARGET_DIR="/src/target/docker-windows" CL="-D_WIN32_WINNT=0x0A00" WAXLAB_REQUIRE_ICON=1 cargo xwin build --release --target x86_64-pc-windows-msvc
    '
    local bin="$ROOT/target/docker-windows/x86_64-pc-windows-msvc/release"
    local dir="$OUT/windows"
    rm -rf "$dir" && mkdir -p "$dir"
    cp "$bin/waxlab-dj.exe" "$dir/WaxLabDJ.exe"
    cp "$bin/waxlab-dj-cli.exe" "$dir/waxlab-dj-cli.exe"
    # Copy DirectML/ORT runtime DLLs (symlinks resolve inside the container) and WebView2Loader.dll
    docker_run bash -c '
        shopt -s nullglob
        for dll in /src/target/docker-windows/x86_64-pc-windows-msvc/release/DirectML.dll /src/target/docker-windows/x86_64-pc-windows-msvc/release/onnxruntime*.dll; do
            [ -e "$dll" ] && cp -L "$dll" /src/build/windows/
        done
        cp "$(find /usr/local/cargo/registry/src -path "*/webview2-com-sys-*/x64/WebView2Loader.dll" | sort -V | tail -1)" /src/build/windows/
    '
    (cd "$dir" && zip -qr "WaxLabDJ-$VERSION-windows-x86_64.zip" *.exe *.dll)
    echo "==> Building Windows installer (NSIS)"
    docker_run makensis -DVERSION="$VERSION" /src/scripts/windows/installer.nsi
}

build_linux() {
    echo "==> Building linux (x86_64)"
    docker_cargo docker-linux build --release
    local bin="$ROOT/target/docker-linux/release"
    local dir="$OUT/linux"
    rm -rf "$dir" && mkdir -p "$dir"
    cp "$bin/waxlab-dj" "$dir/WaxLabDJ"
    cp "$bin/waxlab-dj-cli" "$dir/waxlab-dj-cli"
    # Copy libonnxruntime*.so* inside container where /root/.cache/ort.pyke.io symlinks resolve
    docker_run bash -c '
        shopt -s nullglob
        for so in /src/target/docker-linux/release/libonnxruntime_providers_*.so* /src/target/docker-linux/release/libonnxruntime*.so*; do
            [ -e "$so" ] && cp -L "$so" /src/build/linux/
        done
    '
    (
        cd "$dir"
        shopt -s nullglob
        local files=(WaxLabDJ waxlab-dj-cli libonnxruntime*.so*)
        tar -czf "WaxLabDJ-$VERSION-linux-x86_64.tar.gz" "${files[@]}"
    )
}

FAILED=()
for platform in $(printf '%s\n' "${PLATFORMS[@]}" | awk '!seen[$0]++'); do
    # Subshell outside of `if`, otherwise `set -e` is ignored inside the function
    set +e
    ( set -e; "build_$platform" )
    status=$?
    set -e
    [ $status -ne 0 ] && FAILED+=("$platform")
done

echo
echo "==> Output: $OUT"
find "$OUT" -maxdepth 2 -mindepth 2 \( -name '*.zip' -o -name '*.tar.gz' -o -name '*.exe' -o -name '*.app' -o -name 'WaxLabDJ*' -o -name 'waxlab-dj*' \) | sed "s|$ROOT/||" | sort
if [ ${#FAILED[@]} -gt 0 ]; then
    echo "==> Failed: ${FAILED[*]}" >&2
    exit 1
fi

if [ "$PUBLISH" = 1 ]; then
    TAG="v$VERSION"
    REL_DIR="$OUT/release"
    rm -rf "$REL_DIR" && mkdir -p "$REL_DIR"
    [ -d "$OUT/mac/WaxLabDJ.app" ] && (cd "$OUT/mac" && zip -qry "$REL_DIR/WaxLabDJ-mac.zip" WaxLabDJ.app)
    [ -f "$OUT/windows/WaxLabDJ.exe" ] && cp "$OUT/windows/WaxLabDJ.exe" "$REL_DIR/WaxLabDJ-windows.exe"
    [ -f "$OUT/linux/WaxLabDJ-$VERSION-linux-x86_64.tar.gz" ] && cp "$OUT/linux/WaxLabDJ-$VERSION-linux-x86_64.tar.gz" "$REL_DIR/WaxLabDJ-linux.tar.gz"

    echo "==> Publishing $TAG"
    (
        cd "$ROOT"
        if ! git diff --quiet -- crates/waxlab-shared/Cargo.toml crates/waxlab-dj/Cargo.toml crates/waxlab-dj-cli/Cargo.toml; then
            git add crates/waxlab-shared/Cargo.toml crates/waxlab-dj/Cargo.toml crates/waxlab-dj-cli/Cargo.toml
            git commit -m "Release $TAG"
        fi
        git tag -f "$TAG"
        git push origin HEAD
        git push -f origin "$TAG"

        if command -v gh > /dev/null 2>&1 && gh auth status > /dev/null 2>&1; then
            ASSETS=()
            for f in "$REL_DIR"/*; do
                [ -e "$f" ] && ASSETS+=("$f")
            done
            if gh release view "$TAG" > /dev/null 2>&1; then
                [ ${#ASSETS[@]} -gt 0 ] && gh release upload "$TAG" "${ASSETS[@]}" --clobber
            else
                gh release create "$TAG" "${ASSETS[@]}" --title "WaxLab DJ $TAG" --generate-notes
            fi
            echo "==> GitHub Release $TAG published!"
        else
            echo "==> Tag $TAG pushed! GitHub Actions will build and publish the Release automatically."
        fi
    )
fi
