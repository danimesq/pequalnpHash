#!/usr/bin/env bash
# Build the Rust implementation and place its generated WASM package under /web.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
command -v cargo >/dev/null || { printf 'error: cargo is required\n' >&2; exit 127; }
command -v wasm-pack >/dev/null || { printf 'error: wasm-pack is required\n' >&2; exit 127; }
cd "$ROOT"
wasm-pack build wasm --target web --release --out-dir ../web/pkg --out-name pequalnp_wasm
test -s "$ROOT/web/pkg/pequalnp_wasm_bg.wasm"
printf 'WASM package generated in %s/web/pkg\n' "$ROOT"
