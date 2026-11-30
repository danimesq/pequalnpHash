# 🌈 Browser application

The browser uses the same Rust implementation as the native library and CLI.
There are no JavaScript reimplementations of the hash framing, compositions,
or output encoders.

## Build the local WASM package

Install Rust stable, the `wasm32-unknown-unknown` target, and `wasm-pack`.
Then run:

```bash
./web/build-wasm.sh
```

The command compiles the Rust crate in `/wasm` and copies the generated
JavaScript glue and `pequalnp_wasm_bg.wasm` into `/web/pkg/`. The generated
package is intentionally a build output; CI verifies that it is produced.
GitHub Pages deployment must build it before publishing the `web/` directory.

The browser must be served over HTTP(S), not opened as a `file://` URL.
The WASM module is loaded locally from the same site, with no crypto CDN.

## Validation

Run `cargo test --all-targets` for native tests. The WASM workflow compiles
for `wasm32-unknown-unknown`. Cryptographic known-answer vectors and
independent cross-implementation verification remain release gates.
