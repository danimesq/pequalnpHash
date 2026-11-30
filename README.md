# 🌈 pequalnpHash

Experimental parallel multi-hash compositions and CIDv1 output.

> Research software, not a reviewed cryptographic standard. No claim of post-quantum security, formal proof, or production readiness.

## 🌈 Implementations

The Rust crate is the reference implementation. It provides:
- Native Rust library and CLI.
- Browser bindings compiled to WebAssembly.
- One shared framing, hashing, and encoding implementation across native and browser targets.

Build and test:

```bash
cargo test --all-targets
cargo run --bin pequalnp -- 1 "hello" raw
bash ./web/build-wasm.sh
```

The generated WASM JavaScript glue and binary are placed in `web/pkg/` by the build script and by CI before Pages deployment.

## 🌈 Three constructions

Each component hashes the same canonical framed input independently. Digests are concatenated in the exact order below, with no separators or per-component headers.

| Variant | Output order | Digest size |
|---|---|---:|
| pequalnpHash1 | BLAKE3-256 || Skein-256-256 | 512 bits |
| pequalnpHash2 | BLAKE3-256 || Skein-512-512 || SHA3-512 | 1,280 bits |
| pequalnpHash3 | BLAKE3-256 || SHA3-512 || Skein-1024-1024 | 1,792 bits |

The bit counts above describe the concatenated digest only, excluding Raw or CID envelope metadata.

## 🌈 Output formats

Normal / Raw output displays the literal ASCII marker `24xN` followed by the digest in hexadecimal.

The second output option is a complete CIDv1, rendered as Multibase base32-lowercase (`baf...`). It uses the `raw` content codec (0x55) and embeds the project's experimental Multihash code, digest length, and complete digest. The proposed codes `0x310241`, `0x310242`, and `0x310243` are experimental project identifiers, not public registry assignments. IPFS nodes will not necessarily recognize this custom hash.

## 🌈 Interactive digest map

In **Normal / Raw + Complete** view, click any colored digest segment to highlight the corresponding component and inspect its algorithm, output size, and half-open bit range. The `24xN` marker is shown separately because it is envelope metadata, not part of the digest. The component map follows the exact concatenation order in the specification. CIDv1 output is not segmented this way because its visible Base32 characters encode the entire CID envelope rather than directly exposing component boundaries.

Truncated preview remains a plain abbreviated representation. Copy always retrieves the complete canonical output, never the preview.

## 🌈 Modes and framing

Supported modes: `deterministic`, `salted`, `nonce`, `salt_nonce`. The frame v1 layout is documented in [docs/SPECIFICATION.md](docs/SPECIFICATION.md). It remains a proposal pending cross-implementation vectors.

## 🌈 Security

Never add component security strengths. Hashes are not signatures, MACs, timestamps, or proof of historical authorization. Never use this construction for password storage. Independent cryptographic review and known-answer test vectors remain release gates.
