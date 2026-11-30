# 🌈 Skein implementation

The browser does not load a separate JavaScript Skein package. Skein is provided
by the RustCrypto `skein` crate in the root Rust implementation.

The required exact configurations are selected at compile time:

- `Skein256_256`
- `Skein512_512`
- `Skein1024_1024`

The crate documents the Skein-256, Skein-512, and Skein-1024 state variants,
arbitrary fixed output sizes, and an Apache-2.0 OR MIT license:
https://docs.rs/skein/latest/skein/

The browser build compiles the same Rust source to `wasm32-unknown-unknown`.
Run `./web/build-wasm.sh`; wasm-pack writes its generated JavaScript glue and
`pequalnp_wasm_bg.wasm` into `web/pkg/`. GitHub Pages builds this package
before deployment. There is no runtime crypto CDN dependency.

This is an implementation choice, not a security certification. The release
process still requires official Skein 1.3 known-answer vectors for all three
exact configurations, independent cross-implementation checks, and an audit
of dependency versions and licenses. Do not claim post-quantum security or
production readiness.
