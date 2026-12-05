#!/usr/bin/env bash
# Architecture guard: copied code. Measures duplication with jscpd (blocks of >= 10 lines and
# >= 70 tokens, tests and generated code excluded) and fails above the threshold. Today: frontend
# ~0.2%, Rust ~0.1% (CLAUDE.md, "No repetition"). When it fails, the report lists the copies:
# turn them into a component or a function instead of raising the threshold.
#
# Usage: scripts/check-duplication.sh        (JSCPD=<path to jscpd> to use a local install)

set -euo pipefail
cd "$(dirname "$0")/.."
JSCPD="${JSCPD:-npx --yes jscpd@4.3.0}"
FRONT_MAX=0.5
RUST_MAX=0.3

$JSCPD --min-lines 10 --min-tokens 70 --threshold "$FRONT_MAX" --reporters console \
    --format "typescript,vue,javascript" \
    --ignore "**/generated/**,**/*.spec.ts,**/node_modules/**,**/dist/**" client/src
$JSCPD --min-lines 10 --min-tokens 70 --threshold "$RUST_MAX" --reporters console \
    --format rust --ignore "**/target/**,**/tests/**" crates
echo "duplication ok (frontend <= $FRONT_MAX%, Rust <= $RUST_MAX%)"
