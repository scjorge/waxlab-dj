#!/usr/bin/env bash
# Run the test suites locally on macOS (native), Linux and Windows (both via Docker).
#
# Usage: scripts/test-all.sh [all | mac | linux | windows ...] [-p <crate> ...] [--skip-ui]
#   all (default)   every platform
#   mac             native cargo test (must run on a Mac)
#   linux           Linux x86_64 in the builder container, with real ffmpeg
#   windows         cross-compiled to MSVC (cargo-xwin) and executed under Wine
#                   (no Windows ffmpeg there: ffmpeg tests are skipped with a visible SKIP)
#   -p <crate>      limit to these crates (repeatable); default: whole workspace
#   --skip-ui       don't rebuild the client (it is embedded into waxlab-ui)
#
# Linux/Windows reuse the image and cache volumes of scripts/build.sh. Never touches the user's
# real app data: tests use temporary directories.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
IMAGE="waxlabdj-builder:amd64"
PLATFORMS=()
CRATES=()
SKIP_UI=0
while [ $# -gt 0 ]; do
    case "$1" in
        all) PLATFORMS+=(mac linux windows) ;;
        mac|macos) PLATFORMS+=(mac) ;;
        linux) PLATFORMS+=(linux) ;;
        windows|win) PLATFORMS+=(windows) ;;
        -p) shift; CRATES+=("$1") ;;
        --skip-ui) SKIP_UI=1 ;;
        -h|--help) sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 1 ;;
    esac
    shift
done
[ ${#PLATFORMS[@]} -eq 0 ] && PLATFORMS=(mac linux windows)

PKG_ARGS="--workspace"
if [ ${#CRATES[@]} -gt 0 ]; then
    PKG_ARGS=""
    for c in "${CRATES[@]}"; do PKG_ARGS="$PKG_ARGS -p $c"; done
fi

if [ "$SKIP_UI" = 0 ] && [ ! -d "$ROOT/client/dist" ]; then
    echo "==> Building UI (embedded into waxlab-ui)"
    (cd "$ROOT/client" && pnpm i && pnpm run build)
fi

RESULTS=()

run_mac() {
    if [ "$(uname)" != "Darwin" ]; then echo "==> Skipping mac (not on macOS)"; return 0; fi
    echo "==> macOS: cargo test $PKG_ARGS"
    if [ -z "${SDKROOT:-}" ] && [ -d /Library/Developer/CommandLineTools/SDKs ]; then
        # Same rule as scripts/build.sh: newest SDK not newer than the Command Line Tools
        local clt_major
        clt_major="$(pkgutil --pkg-info=com.apple.pkg.CLTools_Executables 2>/dev/null | awk '/^version/ {print $2}' | cut -d. -f1)"
        if [ -n "$clt_major" ]; then
            SDKROOT="$(ls -d /Library/Developer/CommandLineTools/SDKs/MacOSX[0-9]*.[0-9]*.sdk | awk -v max="$clt_major" -F'MacOSX' '{ split($2, v, "."); if (v[1] + 0 <= max) print }' | sort -V | tail -1)"
            export SDKROOT
        fi
    fi
    local samples="$ROOT/target/contract-samples"
    rm -rf "$samples"
    (cd "$ROOT" && cargo clippy --workspace --release --lib --bins -- -A clippy::all -D clippy::disallowed_methods -D clippy::await_holding_lock \
        && WL_CONTRACT_SAMPLES="$samples" cargo test $PKG_ARGS --release)
    # Contract test (phase 4): the events recorded by the protocol tests typecheck against the
    # generated ServerEvent
    if [ -d "$samples" ] && [ -d "$ROOT/client/node_modules" ]; then
        (cd "$ROOT" && node scripts/check-contract.mjs "$samples")
    fi
}

docker_run() {
    if ! command -v docker > /dev/null || ! docker info > /dev/null 2>&1; then
        echo "Docker is not running, it's needed for Linux / Windows tests" >&2
        return 1
    fi
    docker image inspect "$IMAGE" > /dev/null 2>&1 \
        || docker build -q --platform linux/amd64 -t "$IMAGE" "$ROOT/scripts/docker" > /dev/null
    docker run --rm --platform linux/amd64 \
        -v "$ROOT":/src \
        -v onetagger-cargo-registry:/usr/local/cargo/registry \
        -v onetagger-cargo-git:/usr/local/cargo/git \
        -v waxlab-xwin-cache:/usr/local/xwin-cache \
        -v waxlab-ort-cache:/root/.cache/ort.pyke.io \
        -e XWIN_ARCH=x86_64 -e WL_PKG_ARGS="$PKG_ARGS" -e WL_HOST_ARCH="$(uname -m)" \
        "$IMAGE" bash -c "$1"
}

run_linux() {
    echo "==> Linux x86_64 (Docker): cargo test $PKG_ARGS"
    docker_run '
        set -euo pipefail
        apt-get update -qq && apt-get install -y -qq --no-install-recommends ffmpeg > /dev/null
        export WL_REQUIRE_FFMPEG=1 CARGO_TARGET_DIR=/src/target/docker-linux
        rustup component add clippy > /dev/null 2>&1 || true
        # File-operation lock (refactor 1.20): no disk changes outside waxlab-fs
        cargo clippy --workspace --release --lib --bins -- -A clippy::all -D clippy::disallowed_methods -D clippy::await_holding_lock
        cargo test $WL_PKG_ARGS --release
    '
}

run_windows() {
    echo "==> Windows x86_64 (cargo-xwin + Wine): cargo test $PKG_ARGS"
    docker_run '
        set -euo pipefail
        export CARGO_TARGET_DIR=/src/target/docker-windows CL="-D_WIN32_WINNT=0x0A00"
        UM_LIB="/usr/local/xwin-cache/xwin/sdk/lib/um/x86_64"
        if [ ! -d "$UM_LIB" ]; then
            cargo xwin check -p waxlab-shared --target x86_64-pc-windows-msvc > /dev/null
        fi
        ln -sf directml.lib "$UM_LIB/DirectML.lib"; ln -sf pathcch.lib "$UM_LIB/PathCch.lib"
        rustup component add clippy > /dev/null 2>&1 || true
        # File-operation lock on Windows-only code paths too
        cargo xwin clippy --workspace --release --target x86_64-pc-windows-msvc --lib --bins -- -A clippy::all -D clippy::disallowed_methods -D clippy::await_holding_lock
        cargo xwin test --no-run $WL_PKG_ARGS --release --target x86_64-pc-windows-msvc \
            --message-format=json 2>/dev/null \
            | grep -o "\"executable\":\"[^\"]*\.exe\"" | cut -d\" -f4 \
            | grep -E -- "-[0-9a-f]{16}\.exe$" > /tmp/test-exes.txt  # test harnesses only, not the app binaries
        apt-get update -qq && apt-get install -y -qq --no-install-recommends wine64 > /dev/null
        # UTF-8 locale: without it Wine cannot convert non-ASCII file names (e.g. "ç")
        export WINEDEBUG=-all WINEPREFIX=/tmp/wineprefix LANG=C.UTF-8 LC_ALL=C.UTF-8
        cd /tmp
        /usr/lib/wine/wine64 wineboot > /dev/null 2>&1 || true
        REL=/src/target/docker-windows/x86_64-pc-windows-msvc/release
        # Tests that cannot run under Wine on an emulated x86 (Docker on Apple Silicon / Rosetta):
        # spawning a child process crashes the emulator ("invalid gdt selector"). They run on the
        # real Windows CI runner.
        SKIPS=()
        if [ "${WL_HOST_ARCH:-}" = "arm64" ]; then
            SKIPS=(--skip test_ipc_worker_end_to_end --skip transfer_copy_through_the_worker_end_to_end --skip renamer_preview_changes_nothing_then_rename_moves_the_files --skip loudness_dry_run_reports_and_writes_nothing)
            echo "NOTE: emulated x86 on arm64: skipping ${SKIPS[*]} (runs on the Windows CI)"
        fi
        status=0; EMU_SKIPPED=()
        while read -r exe; do
            [ -n "$exe" ] || continue
            echo "--- $(basename "$exe")"
            # Test executables live in subfolders: put the runtime DLLs (DirectML, onnxruntime)
            # next to them, as the app bundle does
            cp -n "$REL"/*.dll "$(dirname "$exe")/" 2> /dev/null || true
            # On an emulated x86, Rosetta itself crashes some test processes ("rosetta error:
            # invalid gdt selector"), mostly tests that spawn a child process (ffmpeg): that is
            # the emulator, not a failing test. A crash is retried; a test that crashes the
            # emulator twice in a row is skipped (listed at the end) so the rest of the binary
            # still runs. Those tests run on the real Windows CI runner. A failing test still fails.
            EXTRA=(); crashed=""
            for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
                set +e
                /usr/lib/wine/wine64 "$exe" --test-threads=1 "${SKIPS[@]}" "${EXTRA[@]}" 2>&1 | tee /tmp/wl-test-run.log
                rc=${PIPESTATUS[0]}
                set -e
                if [ $rc -ne 0 ] && [ "${WL_HOST_ARCH:-}" = "arm64" ] && grep -q "rosetta error" /tmp/wl-test-run.log; then
                    t=$(grep -o "^test [^ ]* \.\.\. rosetta error" /tmp/wl-test-run.log | head -1 | cut -d" " -f2)
                    if [ -n "$t" ] && [ "$t" = "$crashed" ]; then
                        EXTRA+=(--skip "$t"); EMU_SKIPPED+=("$(basename "$exe"): $t"); crashed=""
                        echo "NOTE: emulator crash (rosetta) twice in $t: skipping it here"
                    else
                        crashed="$t"
                        echo "NOTE: emulator crash (rosetta) in ${t:-?}, retrying $(basename "$exe") (attempt $attempt)"
                    fi
                    continue
                fi
                break
            done
            if [ $rc -eq 53 ]; then
                echo "ERROR: $(basename "$exe") did not start (missing DLL, exit 53)"
            fi
            [ $rc -eq 0 ] || status=1
        done < /tmp/test-exes.txt
        if [ ${#EMU_SKIPPED[@]} -gt 0 ]; then
            echo "NOTE: skipped here after crashing the emulator (they run on the Windows CI):"
            printf "    %s\n" "${EMU_SKIPPED[@]}"
        fi
        exit $status
    '
}

for p in "${PLATFORMS[@]}"; do
    if "run_$p"; then RESULTS+=("$p: OK"); else RESULTS+=("$p: FAILED"); fi
done

echo
echo "==> Summary"
failed=0
for r in "${RESULTS[@]}"; do
    echo "    $r"
    case "$r" in *FAILED) failed=1 ;; esac
done
exit $failed
