#!/usr/bin/env bash
# Build the shared Rust/WASM core into /app/pkg.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
command -v cargo >/dev/null || { printf 'error: cargo is required\n' >&2; exit 127; }
command -v wasm-pack >/dev/null || { printf 'error: wasm-pack is required\n' >&2; exit 127; }
cd "$ROOT"
wasm-pack build wasm --target web --release --out-dir ../app/pkg --out-name pequalnp_wasm
test -s "$ROOT/app/pkg/pequalnp_wasm_bg.wasm"
printf 'WASM package generated in %s/app/pkg\n' "$ROOT"
