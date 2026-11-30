# 🌈 Kubo/IPFS interoperability: CIDv1, raw blocks and UnixFS

**Status:** feasibility assessment; interoperability is not yet demonstrated.

This document evaluates whether CIDs emitted by pequalnpHash can be stored, pinned, retrieved and served by a stock Kubo node. It distinguishes CID structure and UnixFS codecs from the project's experimental custom Multihash codes.

## 🌈 Executive conclusion

| Output | CID structure | Stock Kubo today | What is needed |
|---|---|---|---|
| CIDv1 + `raw` + pequalnpHash multihash | CIDv1, raw codec (`0x55`), custom Multihash | **Not established; expected to be rejected wherever Kubo must resolve/verify the unknown hash** | Register and allow the custom hash implementation in the Kubo dependency/build, then test block put/get, pinning and retrieval |
| CIDv1 UnixFS file DAG | Raw leaves (`0x55`) and DAG-PB internal nodes (`0x70`), each addressed with the custom Multihash | **Not interoperable with an unmodified Kubo build unless it recognizes the custom Multihash** | Same hasher integration, plus byte-for-byte UnixFS importer conformance |
| CIDv1 using a Kubo-supported standard hash | Standard codec and recognized Multihash | Supported subject to Kubo's hash allow-list and normal format constraints | Select a supported hash and matching import profile |

The important distinction is that **CIDv1 is a container format, not a promise that every implementation understands every Multihash code inside it**. The codec tells the reader how to interpret a block; the Multihash tells it how to verify the block. Both must be supported.

A syntactically valid CID can therefore still be unusable by stock Kubo.

## 🌈 What Kubo already supports

Kubo's importer supports CIDv1, configurable hash functions, raw UnixFS leaves, fixed-size chunking, and DAG-PB UnixFS nodes. Current Kubo documentation exposes these import settings:

- `Import.CidVersion`: CIDv1 is supported.
- `Import.UnixFSRawLeaves`: raw leaves are supported.
- `Import.UnixFSChunker`: fixed-size chunking is supported.
- `Import.HashFunction`: selects a Multihash by its registered name, subject to Kubo's security allow-list.
- `ipfs cid hashes --supported`: reports the hash functions allowed by that Kubo build.

References:
- [Kubo configuration: Import](https://github.com/ipfs/kubo/blob/master/docs/config.md#import)
- [Kubo `ipfs add` options](https://docs.ipfs.tech/reference/kubo/cli/#ipfs-add)
- [Kubo RPC API](https://docs.ipfs.tech/reference/kubo/rpc/)
- [UnixFS specification](https://specs.ipfs.tech/unixfs/)
- [IPIP-499: UnixFS CID Profiles](https://specs.ipfs.tech/ipips/ipip-0499/)

These features establish that Kubo has the relevant CID and UnixFS machinery. They do **not** establish that an arbitrary project-defined Multihash code is accepted.

## 🌈 The actual compatibility blocker: custom Multihash codes

pequalnpHash currently proposes these project-specific codes:

| Variant | Code | Digest length |
|---|---:|---:|
| pequalnpHash1 | `0x310241` | 64 bytes |
| pequalnpHash2 | `0x310242` | 160 bytes |
| pequalnpHash3 | `0x310243` | 224 bytes |

They identify the complete ordered parallel composition, not an individual component algorithm. These values are experimental project identifiers, not public registry assignments.

Kubo does not gain an implementation merely because a CID contains a Multihash code. Its Go Multihash stack must be able to resolve that code to a hasher, and Kubo must permit that hasher under its import/security policy. The `Import.HashFunction` setting takes a registered hash name; it is not a generic plug-in field for arbitrary digest code.

Consequently:

1. A third-party application can parse and display the CID without being able to verify or retrieve its block.
2. A stock Kubo node should not be assumed to accept the CID in `ipfs block put`, `ipfs dag put`, `ipfs add`, pinning, Bitswap or gateway retrieval.
3. Adding only the codec or changing the CID string is insufficient.
4. Registering the hasher in the Go Multihash dependency is necessary, but may not be sufficient: Kubo's supported-hash allow-list and importer interfaces also need integration.
5. A Kubo fork or a properly integrated upstream change is the realistic route for native support. A separate gateway/proxy can serve data to custom-aware clients, but that is not equivalent to stock Kubo interoperability.

Do not describe the current custom codes as registered or Kubo-supported.

## 🌈 Raw codec: the simplest integration target

The existing raw CID profile is:

`CIDv1 = version(1) || codec(raw / 0x55) || Multihash`

The raw codec means the block payload is an opaque byte sequence. It is suitable for a single pequalnpHash digest envelope or any other opaque payload whose bytes are exactly the block contents.

There are two separate cases:

- **CID construction:** pequalnpHash can construct a valid CIDv1 byte sequence and render it with Multibase base32.
- **Kubo block service:** Kubo still needs to recognize and verify the embedded Multihash before the block can be treated as content addressed.

The current Rust implementation creates the CID bytes itself. That proves encoding, not Kubo acceptance, storage, pinning, Bitswap exchange or gateway retrieval.

For an initial integration experiment, test a one-block raw CID first. It isolates Multihash registration from UnixFS DAG construction.

## 🌈 UnixFS: feasible format, conditional hash support

UnixFS files are DAGs, not simply raw blocks with a filename attached. In the current pequalnpHash CLI profile:

- CID version: 1.
- Chunker: fixed 256 KiB.
- Layout: balanced.
- Leaves: raw blocks (`0x55`).
- Internal nodes: DAG-PB (`0x70`), containing UnixFS file metadata and links.
- Maximum links per internal file node: 174.
- Every block is addressed using the selected pequalnpHash Multihash.

A file that fits in one chunk can have a raw root block. A larger file has raw leaf blocks and one or more DAG-PB internal nodes. The codec is therefore a property of each block, not one codec that can be applied indiscriminately to the entire file.

Kubo already understands the raw and DAG-PB codecs and UnixFS file structure. The unresolved issue remains the custom Multihash on **every** block. Even if the root node parses correctly, Kubo cannot reliably traverse and verify the DAG if it cannot resolve the hash code of its children.

### Determinism is not yet interoperability

The CLI's current profile (256 KiB, balanced, raw leaves, width 174) is a project-defined recipe. Matching those high-level values is not enough to guarantee the same root CID as Kubo.

Byte-for-byte compatibility also depends on details such as:

- UnixFS protobuf field encoding and field ordering.
- File-size and block-size accounting.
- Link ordering and link metadata.
- The precise balanced-layout grouping rules.
- Empty-file and single-chunk behavior.
- The exact bytes hashed at every DAG level.
- Any importer profile/version changes.

Kubo's newer `unixfs-v1-2025` profile is not the same recipe as this project's current 256 KiB profile: its documented defaults include 1 MiB chunks and other profile parameters. Do not claim matching CIDs merely because both use CIDv1, UnixFS and raw leaves.

The project CLI currently documents the 256 KiB recipe and explicitly says Kubo conformance fixtures are required before byte-for-byte interoperability is claimed.

## 🌈 Recommended integration path

### Phase 1: freeze the pequalnpHash block-hash contract

Before touching Kubo, specify and test the exact bytes hashed for each block type:

- Raw leaf: define whether the Multihash is computed over the exact raw block bytes or over a domain-separated frame. The current CLI uses a domain-separated pequalnpHash frame with context `pequalnpHash/unixfs-block`.
- DAG-PB node: define the same rule for the exact serialized DAG-PB bytes.
- Keep the Multihash code, digest length and variant mapping stable for the selected experimental profile.
- Publish independent test vectors containing block bytes, expected digest, Multihash bytes and full CID bytes.

This is essential: Kubo's normal content-addressing verification hashes the block bytes according to the Multihash. If the Rust CLI hashes a different framed representation, a Kubo hasher that simply computes pequalnpHash over the received block bytes will not reproduce the CID. The framing contract must be identical on both sides.

### Phase 2: prove raw-block compatibility in a custom Kubo build

1. Implement the pequalnpHash Multihash in a Go package compatible with the Multihash interfaces used by the Kubo version being targeted.
2. Register all three codes and their digest sizes in the Multihash registry used by that build.
3. Integrate the hash names/codes into Kubo's accepted-hash policy where required; do not bypass its security checks globally.
4. Build Kubo with the integration.
5. Run `ipfs cid hashes --supported` and confirm the intended names are listed.
6. Use a Rust-generated raw CID and exact block bytes to test `ipfs block put`, `ipfs block get`, `ipfs block stat`, pinning, and retrieval from a second node.
7. Verify that invalid block bytes are rejected and that the returned bytes are identical.

The exact CLI flags for `block put` and `dag put` vary by Kubo version; use that build's `ipfs block put --help` and RPC documentation rather than copying an unverified command.

### Phase 3: UnixFS conformance

Once raw blocks pass:

1. Generate fixtures for empty files, files smaller than one chunk, exactly one chunk, one byte over a chunk, multiple chunks, and enough chunks to cross the 174-link boundary.
2. Import the same files with the Rust CLI and the custom Kubo build.
3. Compare every block's bytes, codec, Multihash and CID, not just the root CID.
4. Test UnixFS traversal and file extraction in both directions.
5. Pin and retrieve the root from a separate peer.
6. Export/import CAR and verify that the complete DAG survives round trips.
7. Only then document the profile as Kubo-compatible, naming the exact Kubo version and profile parameters.

A passing root-CID comparison is useful, but block-by-block fixtures make failures diagnosable.

### Phase 4: upstream or maintain a compatibility layer

Choose one explicit support model:

- **Kubo fork:** fastest way to validate native integration, but creates a maintenance/rebase burden.
- **Upstream Kubo/Go Multihash support:** best long-term interoperability path; requires review of code registration, security policy, tests and compatibility expectations.
- **Custom-aware gateway or service:** useful for serving content to clients that understand pequalnpHash, but must not be marketed as stock Kubo support.

A generic Kubo plugin should not be assumed to exist for adding arbitrary Multihash implementations at runtime.

## 🌈 Interoperability test matrix

| Test | Stock Kubo | Custom Kubo build |
|---|---|---|
| Parse/display CID text | A generic CID parser may parse it; hash recognition is separate | Must pass |
| Verify a raw block | Not assumed | Required |
| Store and retrieve raw block | Not assumed | Required |
| Pin custom raw CID | Not assumed | Required |
| Traverse custom UnixFS DAG | Not assumed | Required |
| Retrieve via Bitswap from another peer | Not assumed | Required |
| Serve through Kubo HTTP gateway | Not assumed | Required |
| Match Rust and Kubo UnixFS root CIDs | Not established | Required after block-level conformance |

“Not assumed” is deliberate: until a test is run against a named Kubo release, it is not a compatibility result.

## 🌈 Current pequalnpHash implementation status

The repository currently contains:

- Rust CIDv1 encoding for the `raw` codec.
- Experimental Multihash codes for H1/H2/H3.
- A CLI UnixFS builder using raw leaves and DAG-PB internal nodes.
- A local blockstore output option for the generated UnixFS blocks.
- A documented warning that Kubo conformance fixtures are still required.

It does **not** currently contain a Kubo integration, a Go Multihash implementation, an upstream registration, or a passing Kubo interoperability test suite.

The current UnixFS builder should be treated as an experimental project profile until those tests exist.

## 🌈 Final assessment

**Yes, the architecture is feasible. No, the current CIDs should not yet be advertised as directly serviceable by stock Kubo.**

The raw codec and UnixFS DAG formats are already part of Kubo's world. The custom pequalnpHash Multihash is the gate. First make one raw block verifiable in a custom Kubo build; then prove UnixFS byte-for-byte with fixtures; finally pursue upstream support or maintain a clearly identified fork.

This is an interoperability engineering task, not a CID-format redesign.
