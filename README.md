# 🌈 pequalnpHash

Experimental parallel multi-hash compositions with a Rust reference library, native CLI and browser laboratory.

> Research software, not a reviewed cryptographic standard. No claim of post-quantum security, formal proof, or production readiness.

## 🌈 A personal note

> Yes, this is overkill. This doesn't mean it shouldn't exist **AND** it won't be needed someday. Let things just exist, just be available!

## 🌈 Project surfaces
- **Project website:** repository root, deployed at `/`.
- **Browser laboratory:** `/app/`.
- **Rust library:** crate `pequalnphash`.
- **Native executable:** `pequalnphash`.
- **Technical docs:** [docs/](docs/).

## 🌈 References

- [Cryptography Incident Review Group (CIRG)](https://cirg.org/) — an independent group of cryptographers aiming to review cryptanalytic advances and advise on disclosure, communication with affected parties, and cryptographic resilience. This is a contextual reference only; CIRG has not reviewed or endorsed pequalnpHash.

## 🌈 Rust CLI

Install from source:

```bash
cargo install --path .
pequalnphash --help
```

Prebuilt executables are published for Linux, macOS and Windows on version tags. Download the archive from [GitHub Releases](https://github.com/danimesq/pequalnpHash/releases), extract it, and run `pequalnphash --help`. Each release includes a `SHA256SUMS` file.

Examples:

```bash
pequalnphash hash --variant 3 --text "Perla" --format raw
pequalnphash hash --variant 3 --text "Perla" --format cid --codec raw
pequalnphash hash --variant 3 --file ./archive.bin --format cid --codec unixfs --blockstore ./blocks
```

The UnixFS profile uses CIDv1, balanced layout, 256 KiB fixed-size chunks, raw leaves, width 174 and DAG-PB internal nodes. The selected pequalnpHash composition is used as the multihash for every block. The profile must pass Kubo conformance fixtures before byte-for-byte interoperability is claimed.

The browser currently emits CIDv1 with the raw codec (0x55) and labels it explicitly. UnixFS file DAG generation is exposed by the native CLI.

## 🌈 Kubo / IPFS interoperability

See [Kubo/IPFS interoperability: CIDv1, raw blocks and UnixFS](docs/KUBO_IPFS_INTEROPERABILITY.md) for the feasibility assessment, the custom-Multihash compatibility blocker, the proposed Kubo integration path and the required conformance test matrix.

**Current status:** CIDv1 and UnixFS formats are structurally compatible with Kubo's data model, but stock Kubo support for pequalnpHash's experimental Multihash codes has not been demonstrated. Do not claim native Kubo interoperability until raw-block verification and UnixFS conformance tests pass against a named Kubo version.

## 🌈 Three constructions

| Variant | Output order | Digest size |
|---|---|---:|
| pequalnpHash1 | BLAKE3-256 || Skein-256-256 | 512 bits |
| pequalnpHash2 | BLAKE3-256 || Skein-512-512 || SHA3-512 | 1,280 bits |
| pequalnpHash3 | BLAKE3-256 || SHA3-512 || Skein-1024-1024 | 1,792 bits |

The bit counts describe digest output sizes, not security strength. All components receive the same canonical framed input independently. The default frame v2 omits the composition identifier, so the BLAKE3-256 component is shared across H1/H2/H3 for identical inputs. The old variant-specific frame v1 remains available only through an advanced browser option and a hidden CLI compatibility switch.

## 🌈 Performance and deployment viability

See [Performance and deployment viability](docs/PERFORMANCE_AND_VIABILITY.md) for the comparison of H1/H2/H3, tiny and large file workloads, current and future hardware considerations, benchmark methodology, and the Iroh/BLAKE3 architectural comparison.

**Initial assessment:** H1 is the lowest-cost candidate among the three, while H2/H3 produce larger identifiers and require three component hashes over the full input. These are expectations from the construction, not measured performance results. The repository does not yet publish comparative benchmarks.

Iroh's existing blob protocol relies on BLAKE3-specific verified-streaming and range-proof capabilities. The proposed integration is to retain BLAKE3 for Iroh transport verification and use pequalnpHash as a separately authenticated application/content identity, rather than assuming H1/H2/H3 can directly replace BLAKE3 inside iroh-blobs.

## 🌈 Backup-embedded cryptography

pequalnpHash is one half of the **backup-embedded cryptography** philosophy shared with [pequalnpSign](https://github.com/danimesq/pequalnpSign): embed multiple independent cryptographic representations so long-lived artifacts do not depend on one algorithm alone. Hash provides integrity/content-identity redundancy; Sign explores authenticity redundancy through composite signatures. See [the shared design rationale](docs/BACKUP_EMBEDDED_CRYPTOGRAPHY.md).

## 🌈 Motivation and security

The project explores algorithm diversity and larger concatenated outputs amid uncertainty about future cryptanalytic capabilities. The Riemann hypothesis, P versus NP, quantum algorithms and practical cryptanalysis are distinct topics. A hypothetical P = NP result would not automatically make every primitive practically breakable; consequences depend on the actual algorithms, polynomial degrees, constants and assumptions.

The project makes no post-quantum security claim. Do not add component strengths. Hashes do not authenticate authorship, freshness or historical authorization. Never use this construction for password storage.

## 🌈 Build and test

```bash
cargo test --all-targets
cargo run --bin pequalnphash -- --help
bash ./app/build-wasm.sh
```

The Rust CI checks all native targets and builds the browser WASM package. Tagging a version matching `v*` starts the release workflow: tests and CLI smoke checks run first, then native release binaries are built on Linux, macOS and Windows and published with SHA-256 checksums.
