# 🌈 Browser application

The browser laboratory is published at `/app/` and uses the shared Rust implementation compiled to WebAssembly. Run `bash ./app/build-wasm.sh` from the repository root to generate `app/pkg/`.

The current browser CIDv1 encoder emits the `raw` content codec (0x55), not a UnixFS/LinuxFS file DAG. The output status explicitly identifies the raw codec. UnixFS file DAG generation is provided by the native CLI profile.
