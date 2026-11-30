# 🌈 pequalnpHash specification

> Experimental proposal. Not standardized, formally proven, or independently reviewed.

## Parallel composition

These are **parallel digest concatenations**, not sequential cascades. Every component receives the same canonical framed input. `||` means concatenation of the complete component outputs. No separators, per-component headers, or truncation are permitted.

| Variant | Normative output order | Component sizes | Total digest |
|---|---|---|---:|
| pequalnpHash1 | BLAKE3-256 || Skein-256-256 | 256 + 256 bits | 512 bits |
| pequalnpHash2 | BLAKE3-256 || Skein-512-512 || SHA3-512 | 256 + 512 + 512 bits | 1,280 bits |
| pequalnpHash3 | BLAKE3-256 || SHA3-512 || Skein-1024-1024 | 256 + 512 + 1,024 bits | 1,792 bits |

The values above describe digest output sizes, not collision resistance or security strength.

## Raw output

Prefix the complete digest with the literal four ASCII characters:
- `24x1` + H1: 512-bit digest, 544-bit encoded output.
- `24x2` + H2: 1,280-bit digest, 1,312-bit encoded output.
- `24x3` + H3: 1,792-bit digest, 1,824-bit encoded output.

The 32-bit prefix is output metadata, not part of the hash input.

## Multihash output

Wire format: `varint(multicodec-code) || varint(digest-length-in-octets) || digest`.

| Variant | Proposed code | Decimal | Digest size |
|---|---:|---:|---:|
| Hash1 | 0x310241 | 3211841 | 512 bits |
| Hash2 | 0x310242 | 3211842 | 1,280 bits |
| Hash3 | 0x310243 | 3211843 | 1,792 bits |

The Multihash length field is encoded in octets because that is the wire-format convention. The ASCII `24xN` marker MUST NOT appear in Multihash. Each custom code identifies the complete ordered composition. Component boundaries are fixed by this specification, not delimited in the digest. These are proposed private-use identifiers, not public registry assignments. Public interoperability requires registration/coordination.

## Digest offsets

Offsets are shown in bits:
- Hash1: BLAKE3 [0,256), Skein-256 [256,512).
- Hash2: BLAKE3 [0,256), Skein-512 [256,768), SHA3-512 [768,1,280).
- Hash3: BLAKE3 [0,256), SHA3-512 [256,768), Skein-1024 [768,1,792).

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

Lengths are measured in octets. Mode and field presence MUST agree. This framing proposal needs cross-implementation vectors before it is frozen as interoperable v1. The raw marker and Multihash header are not part of the frame.

## Verification

Parse the marker or Multihash code, enforce exact length, reconstruct the same frame from payload and stored metadata, compute every component independently, concatenate in normative order, and compare the complete digest. Never regenerate salt/nonce during verification.

## Security cautions

Digest length is not security strength. Never add component strengths. Analyze collision, preimage, second-preimage, multi-target, quantum, and implementation attacks separately. BLAKE3-256 remains a 256-bit digest. Algorithm diversity is not a proof of composition security.

Hashes do not authenticate authorship or prove historical inclusion. Use signatures and authenticated append-only logs/witnessed Merkle roots where provenance matters. Never use pequalnpHash for password storage; use Argon2id or another dedicated password KDF.

## Browser implementation

The browser calls the same Rust implementation compiled to WebAssembly. The local generated package is loaded from `./pkg/pequalnp_wasm.js`; GitHub Pages must build this package before uploading the `web/` directory. There is no runtime cryptography CDN dependency.

## Release gates

Freeze framing and publish vectors; independently reproduce component outputs; test all variants/modes and raw/Multihash round trips; reject malformed encodings; audit dependencies and licenses; obtain independent cryptographic review before production claims.
