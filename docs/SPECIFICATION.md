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

In the browser display, the literal ASCII marker (`24xN`) is shown directly, followed by the digest in hexadecimal. The 32-bit prefix is output metadata, not part of the hash input.

### Interactive component marking

In the browser's **Normal / Raw + Complete** view, each digest component is rendered as a separately clickable segment. Selecting a segment highlights it and its legend entry; selecting it again clears the mark. The legend reports the component algorithm, bit length, and half-open digest bit range. The marker `24xN` is displayed separately and is not treated as a digest component.

| Variant | Component | Digest bit range |
|---|---|---:|
| H1 | BLAKE3-256 | [0, 256) |
| H1 | Skein-256-256 | [256, 512) |
| H2 | BLAKE3-256 | [0, 256) |
| H2 | Skein-512-512 | [256, 768) |
| H2 | SHA3-512 | [768, 1,280) |
| H3 | BLAKE3-256 | [0, 256) |
| H3 | SHA3-512 | [256, 768) |
| H3 | Skein-1024-1024 | [768, 1,792) |

This marking is a visualization of the concatenation layout. It does not modify, reorder, or re-hash any digest bytes. CIDv1 and truncated previews remain unsegmented views; copying always returns the complete canonical output.

## CIDv1 output

The browser's second output option is a complete **CIDv1**, not a bare Multihash. Its binary structure is:

`varint(version=1) || varint(content-codec=raw/0x55) || multihash`

The Multihash portion is:

`varint(multicodec-code) || varint(digest-length-in-octets) || digest`

| Variant | Proposed Multihash code | Digest size |
|---|---:|---:|
| Hash1 | 0x310241 | 512 bits |
| Hash2 | 0x310242 | 1,280 bits |
| Hash3 | 0x310243 | 1,792 bits |

The CID is rendered using Multibase base32-lowercase, whose textual prefix is `b`. It therefore has the familiar `baf...` shape. The content codec is `raw` (0x55), appropriate for an opaque byte string. The ASCII `24xN` marker is not included in CIDv1. The browser's visualization selector can show either the complete encoded value or a shortened preview that preserves the beginning and end. The clipboard action always copies the complete canonical output, never the preview.

The length field inside Multihash is encoded in octets because that is the wire-format convention. Each proposed custom code identifies the complete ordered composition. These codes are experimental project identifiers, not public registry assignments. A structurally valid CID does not imply that IPFS implementations recognize or can verify this custom hash. Public interoperability requires registration/coordination.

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

All components receive the same canonical frame. The default is **frame v2**, which deliberately omits the composition/variant identifier so the BLAKE3-256 component is identical across pequalnpHash1, pequalnpHash2 and pequalnpHash3 when all message fields are identical.

Frame v2 fields, in order:
1. fixed ASCII label `pequalnpHash`;
2. one-byte frame version (`2`);
3. one-byte mode ID (0 deterministic, 1 salted, 2 nonce, 3 salt_nonce);
4. context length (u32 big-endian) + context bytes;
5. salt length (u32 big-endian) + salt bytes (zero if absent);
6. nonce length (u32 big-endian) + nonce bytes (zero if absent);
7. payload length (u64 big-endian) + payload bytes.

An opt-in **legacy frame v1** inserts the one-byte variant ID (1, 2, 3) after the version byte. This compatibility mode restores variant-specific frames and therefore produces different BLAKE3 components across H1/H2/H3. It is disabled by default and exposed only as an advanced browser option; the native CLI accepts the undocumented compatibility switch `--include-variant-id`.

Lengths are measured in octets. Mode and field presence MUST agree. The frame version makes the two layouts unambiguous. The raw marker and Multihash header are not part of the frame. Both layouts remain experimental and require cross-implementation test vectors before interoperability claims.

## Verification

Parse the marker or Multihash code, enforce exact length, reconstruct the same frame from payload and stored metadata, compute every component independently, concatenate in normative order, and compare the complete digest. Never regenerate salt/nonce during verification.

## Security cautions

Digest length is not security strength. Never add component strengths. Analyze collision, preimage, second-preimage, multi-target, quantum, and implementation attacks separately. BLAKE3-256 remains a 256-bit digest. Algorithm diversity is not a proof of composition security.

Hashes do not authenticate authorship or prove historical inclusion. Use signatures and authenticated append-only logs/witnessed Merkle roots where provenance matters. Never use pequalnpHash for password storage; use Argon2id or another dedicated password KDF.

## Browser implementation

The browser calls the same Rust implementation compiled to WebAssembly. The local generated package is loaded from `./pkg/pequalnp_wasm.js`; GitHub Pages must build this package before uploading the `web/` directory. There is no runtime cryptography CDN dependency.

## Release gates

Freeze frame v2 and publish vectors; independently reproduce component outputs; test all variants/modes and raw/CIDv1 round trips; reject malformed encodings; audit dependencies and licenses; obtain independent cryptographic review before production claims.

## Browser detector and version identification

The browser laboratory exposes three tabs: Generate, Detect collision, and Identify version.

The Identify version tab accepts a complete Raw envelope (24xN followed by hexadecimal digest bytes) or a CIDv1 Base32 string. Raw identification uses the explicit marker and enforces the exact digest length. CID identification validates CIDv1, the raw content codec, the project's Multihash code, the declared digest length, and exact input exhaustion. Unknown codes and malformed encodings are rejected rather than guessed. The custom Multihash codes remain experimental identifiers.

The Detect collision tab accepts a trusted reference envelope and a candidate message. It parses the reference to identify H1/H2/H3, reconstructs the candidate frame using the supplied context and original mode metadata, computes the selected composition, and compares each component byte range independently. Salt and nonce values must be supplied exactly as used to create the reference; they cannot be recovered from a digest.

A matching component with other components differing is reported as a partial component match. It is evidence of matching component output for the tested candidate, not proof of intent, exploitability, or a collision in the complete composition. A complete match means every component and therefore the complete digest matches. The detector does not infer the original message from a digest and does not authenticate the reference's provenance.
