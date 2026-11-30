# 🌈 pequalnpHash

Experimental parallel multi-hash compositions and Multihash envelopes.

> **Research software, not a reviewed cryptographic standard.** No claim of post-quantum security, formal proof, or production readiness.

## 🌈 Three constructions

Each component hashes the same canonical framed input independently. Digests are concatenated in the exact order below, with no separators or per-component headers.

| Variant | Output order | Digest |
|---|---|---:|
| pequalnpHash1 | BLAKE3-256 || Skein-256-256 | 64 bytes |
| pequalnpHash2 | BLAKE3-256 || Skein-512-512 || SHA3-512 | 160 bytes |
| pequalnpHash3 | BLAKE3-256 || SHA3-512 || Skein-1024-1024 | 224 bytes |

These are parallel compositions, not cascades. Digest length is not a security-strength claim.

## 🌈 Output formats

**Raw:** literal ASCII prefix + complete digest:
- `24x1` + 64 bytes
- `24x2` + 160 bytes
- `24x3` + 224 bytes

**Multihash:** one custom code + digest length + complete concatenated digest. The ASCII `24xN` marker is omitted.

| Variant | Proposed code | Digest |
|---|---:|---:|
| pequalnpHash1 | `0x310241` | 64 bytes |
| pequalnpHash2 | `0x310242` | 160 bytes |
| pequalnpHash3 | `0x310243` | 224 bytes |

Codes are project-proposed private-use identifiers, not public registry assignments.

## 🌈 Operation modes

All variants support `deterministic`, `salted`, `nonce`, and `salt_nonce`. Salt and nonce are distinct length-delimited fields in a canonical versioned frame supplied identically to every component. Neither authenticates data or prevents replay by itself. This is not a password hashing scheme.

## 🌈 Browser app

See [web/](web/). It is a static site and loads pinned npm packages from an external CDN at runtime, without local `node_modules`.

**Known blocker:** a trustworthy browser-compatible npm provider for all exact Skein configurations has not yet been verified. The app fails closed and will not emit a partial digest until a provider passes official Skein 1.3 known-answer tests. See [web/README.md](web/README.md).

## 🌈 Security

Never add component security strengths. BLAKE3-256 remains a 256-bit digest. Hashes are not signatures, MACs, timestamps, or proof of historical authorization. Independent cryptographic review is required before production use.
