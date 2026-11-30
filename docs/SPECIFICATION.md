# 🌈 pequalnpHash specification

> Experimental proposal. Not standardized, formally proven, or independently reviewed.

## Parallel composition

These are **parallel digest concatenations**, not sequential cascades. Every component receives the same canonical framed bytes. `||` means byte concatenation. No separators, per-component headers, or truncation are permitted.

| Variant | Normative output order | Lengths | Total |
|---|---|---:|---:|
| pequalnpHash1 | BLAKE3-256 || Skein-256-256 | 32 + 32 | 64 bytes |
| pequalnpHash2 | BLAKE3-256 || Skein-512-512 || SHA3-512 | 32 + 64 + 64 | 160 bytes |
| pequalnpHash3 | BLAKE3-256 || SHA3-512 || Skein-1024-1024 | 32 + 64 + 128 | 224 bytes |

## Raw output

Prefix the complete digest with the literal four ASCII bytes:
- `24x1` (hex 32 34 78 31) + H1, total 68 bytes.
- `24x2` (hex 32 34 78 32) + H2, total 164 bytes.
- `24x3` (hex 32 34 78 33) + H3, total 228 bytes.

The prefix is output metadata, not part of the hash input.

## Multihash output

Wire format: `varint(multicodec-code) || varint(digest-length-in-bytes) || digest`.

| Variant | Proposed code | Decimal | Digest bytes |
|---|---:|---:|---:|
| Hash1 | 0x310241 | 3217985 | 64 |
| Hash2 | 0x310242 | 3217986 | 160 |
| Hash3 | 0x310243 | 3217987 | 224 |

The ASCII `24xN` marker MUST NOT appear in Multihash. Each custom code identifies the complete ordered composition. Component boundaries are fixed by this specification, not delimited in the digest. These are proposed private-use identifiers, not public registry assignments. Public interoperability requires registration/coordination.

Unsigned varints use base-128, least-significant group first. Reject non-canonical/overlong encodings, truncation, unknown codes, and lengths inconsistent with the selected code.

## Digest offsets

Zero-based byte offsets:
- Hash1: BLAKE3 [0,32), Skein-256 [32,64).
- Hash2: BLAKE3 [0,32), Skein-512 [32,96), SHA3-512 [96,160).
- Hash3: BLAKE3 [0,32), SHA3-512 [32,96), Skein-1024 [96,224).

## Four operation modes

| Mode | Salt | Nonce |
|---|---|---|
| deterministic | absent | absent |
| salted | present | absent |
| nonce | absent | present |
| salt_nonce | present | present |

Salt is normally random and public; store it for verification. Nonce is caller-supplied and needs a defined uniqueness scope. They are separate typed, length-delimited fields. Neither authenticates data or prevents replay by itself.

All components receive the same canonical frame. Proposed frame v1 fields, in order:
1. fixed ASCII label `pequalnpHash`;
2. one-byte frame version;
3. one-byte variant ID (1, 2, 3);
4. one-byte mode ID (0 deterministic, 1 salted, 2 nonce, 3 salt_nonce);
5. context length (u32 big-endian) + context bytes;
6. salt length (u32 big-endian) + salt bytes (zero if absent);
7. nonce length (u32 big-endian) + nonce bytes (zero if absent);
8. payload length (u64 big-endian) + payload bytes.

Lengths are bytes. Mode and field presence MUST agree. This framing proposal needs cross-implementation vectors before it is frozen as interoperable v1. The raw marker and Multihash header are not part of the frame.

## Verification

Parse the marker or Multihash code, enforce exact length, reconstruct the same frame from payload and stored metadata, compute every component independently, concatenate in normative order, and compare the complete digest. Never regenerate salt/nonce during verification.

## Security cautions

Digest length is not security strength. Never add component strengths. Analyze collision, preimage, second-preimage, multi-target, quantum, and implementation attacks separately. BLAKE3-256 remains a 256-bit digest. Algorithm diversity is not a proof of composition security.

Hashes do not authenticate authorship or prove historical inclusion. Use signatures and authenticated append-only logs/witnessed Merkle roots where provenance matters. Never use pequalnpHash for password storage; use Argon2id or another dedicated password KDF.

## Browser dependency policy

The static app imports pinned npm packages from an external CDN at runtime and does not require local `node_modules`. A Skein provider is acceptable only if it supports all exact state/output pairs and passes official Skein 1.3 known-answer tests for Skein-256-256, Skein-512-512, and Skein-1024-1024. Fail closed if unavailable.

## Release gates

Freeze framing and publish vectors; independently reproduce component outputs; test all variants/modes and raw/Multihash round trips; reject malformed encodings; audit dependencies, licenses and CDN supply chain; obtain independent cryptographic review before production claims.
