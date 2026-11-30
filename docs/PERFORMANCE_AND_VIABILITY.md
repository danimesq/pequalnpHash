# 🌈 pequalnpHash performance and deployment viability

**Status:** engineering assessment and benchmark plan, not a performance benchmark or cryptographic security proof.

This document evaluates all three current pequalnpHash compositions against practical workloads: present-day CPUs, a 5–10 year planning horizon, tiny files, large files, content-addressed storage, and the design choices made by Iroh.

## 🌈 Executive summary

The three variants make different trade-offs. H1 is the smallest composition, H2 and H3 produce larger outputs and include more component algorithms. All three process the same canonical input independently through every component.

| Variant | Components | Digest bytes | Digest bits | Practical expectation |
|---|---|---:|---:|---|
| pequalnpHash1 | BLAKE3-256 + Skein-256-256 | 64 B | 512 | Lowest-cost pequalnpHash option; still performs two full component hashes |
| pequalnpHash2 | BLAKE3-256 + Skein-512-512 + SHA3-512 | 160 B | 1,280 | Higher CPU and identifier/storage overhead; three full component hashes |
| pequalnpHash3 | BLAKE3-256 + SHA3-512 + Skein-1024-1024 | 224 B | 1,792 | Largest output and likely the most expensive profile; three full component hashes, including the 1024-bit Skein output |

These are workload expectations, not measured rankings. Exact throughput must be benchmarked on the target hardware and implementation.

**Initial recommendation:**
- Keep H1 as the default candidate for general-purpose experimentation, subject to benchmarks and cryptographic review.
- Treat H2 and H3 as opt-in research profiles for applications that can justify their extra cost and larger identifiers.
- Do not select a variant solely because its digest is longer.
- For Iroh interoperability, use BLAKE3 as the native blob-transfer integrity hash and carry a pequalnpHash identity as a separately verified application/IPLD identifier, unless Iroh adds an explicitly supported generic-hash protocol.

## 🌈 What the implementation actually does today

The Rust implementation in `src/lib.rs` constructs one canonical frame and passes that same frame to each component. The components are concatenated in the normative order.

The current implementation calls the components sequentially:

- H1: BLAKE3, then Skein-256.
- H2: BLAKE3, then Skein-512, then SHA3-512.
- H3: BLAKE3, then SHA3-512, then Skein-1024.

There is no Rayon dependency or component-level parallel execution in the current `Cargo.toml`. BLAKE3 itself uses its optimized tree/SIMD implementation where supported, but that does not mean the three independent algorithms in one pequalnpHash variant run concurrently.

For a payload of N bytes, the current design feeds approximately N bytes to each component: about 2N bytes of aggregate algorithm input for H1 and 3N for H2/H3, excluding framing, setup, memory traffic and implementation-specific internal work. This is not a claim that wall-clock time is exactly 2x or 3x a single hash. Different algorithms have different costs, and fixed overhead matters for small inputs.

### A potential optimization

The components are independent after the canonical frame is built. A future implementation could evaluate them concurrently, then concatenate their outputs in the fixed normative order.

That could reduce wall-clock latency on machines with spare cores, but it does not reduce total CPU work. For large inputs, parallel components may compete for memory bandwidth and CPU resources. For small inputs, thread scheduling and synchronization can cost more than the hashing itself.

Any parallel implementation must preserve exactly the same output bytes and pass the same cross-implementation test vectors. It should be benchmarked against the current sequential implementation rather than assumed faster.

## 🌈 Current computing: what determines the cost

Hashing cost depends on more than the number of output bits:

1. The compression/permutation design and rounds of each algorithm.
2. The implementation quality and available SIMD instructions.
3. CPU architecture: x86-64, ARM64, mobile SoCs, embedded processors and WASM runtimes differ.
4. Payload size and whether the input is already in cache.
5. Whether the application hashes one file or many independent files.
6. Whether I/O, storage, network or memory bandwidth is already the bottleneck.
7. Whether component work is sequential or parallel.

BLAKE3 is specifically designed for high throughput and tree parallelism. Its official implementation provides SIMD paths including SSE, AVX and NEON, plus optional multithreading. The BLAKE3 paper explains that thread-level parallelism is not beneficial for every input size: below roughly 128 KiB in its cited benchmark environment, scheduling overhead could make additional threads slower. That threshold is not universal and must not be copied as a fixed tuning constant for pequalnpHash.

References:
- [Official BLAKE3 implementation and performance overview](https://github.com/BLAKE3-team/BLAKE3)
- [BLAKE3 specification and performance discussion](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.tex)
- [BLAKE3 verified streaming design](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf)

The official BLAKE3 performance charts are useful evidence for BLAKE3's architecture, not a benchmark of pequalnpHash, Skein or SHA3 on today's target machines.

## 🌈 Tiny files and high-object-count workloads

For tiny payloads, fixed overhead can dominate:

- frame construction and length encoding;
- initializing each algorithm state;
- calling two or three hash implementations;
- allocating and concatenating output buffers;
- constructing CIDs and Multibase strings;
- database/index writes and network round trips.

The digest size also matters to systems that store identifiers repeatedly.

| Variant | Binary digest | Extra digest bytes vs BLAKE3-256 |
|---|---:|---:|
| BLAKE3-256 reference | 32 B | baseline |
| H1 | 64 B | +32 B |
| H2 | 160 B | +128 B |
| H3 | 224 B | +192 B |

A CID contains more than its digest: version, codec, Multihash code and length are also encoded. The table isolates only the digest contribution. Base32 text expands the binary representation further.

For a single tiny file, the difference may be immaterial. For millions or billions of objects, indexes, link tables, manifests, caches, database keys, CAR files and network metadata, repeated extra bytes accumulate.

UnixFS deserves special attention: a large file is represented by multiple blocks and links. A wider Multihash increases the size of each CID embedded in DAG-PB links and repeated in CAR/index structures. This cost scales with the number of blocks and links, not just the size of the root CID.

**Implication:** H1 is the more plausible first candidate for small-object stores. H2/H3 need a concrete application requirement to justify their extra CPU and identifier footprint.

Do not confuse CID length with payload size: the file's raw bytes are not expanded by the digest size, but the content-addressing metadata is.

## 🌈 Large files, backups, media and disk images

Large files expose sustained throughput and memory-bandwidth costs.

Every pequalnpHash component must process the full canonical payload. In the current sequential implementation, H2 and H3 make three component passes over the framed input; H1 makes two. BLAKE3's tree structure permits parallel chunk hashing internally. SHA3 and Skein have their own implementation and parallelization characteristics; no equivalent performance should be assumed without measurements.

For large files, measure:
- sustained GiB/s, not just a single short hash latency;
- CPU-seconds per GiB and total CPU utilization;
- peak memory and allocation count;
- cold-cache and warm-cache behavior;
- single-file and multi-file concurrent throughput;
- power consumption on mobile/embedded devices;
- whether hashing keeps up with NVMe, network or RAM throughput.

If hashing is faster than the storage/network path, the difference may be invisible to users. If it is slower, it becomes a bottleneck. The answer will vary by hardware and workload.

### Chunking does not automatically give verified streaming

A content-addressed file can be chunked into a DAG, but that alone does not provide Iroh-style verified streaming. A receiver needs a proof structure and a protocol that can validate each received range against a trusted root without downloading the entire file.

BLAKE3's tree structure and Bao proofs provide this capability. A pequalnpHash CID over a complete file, or a UnixFS DAG whose blocks use pequalnpHash, does not automatically inherit Bao compatibility. A separate authenticated proof format and protocol would need to be designed and reviewed.

## 🌈 Why Iroh chose BLAKE3

Iroh's choice is unusually instructive because it is an explicit systems-design decision, not merely a leaderboard result.

Iroh's blob protocol uses BLAKE3 content addressing and makes extensive use of BLAKE3-specific properties:

- **Tree hashing:** data is divided into 1 KiB BLAKE3 chunks and combined into a root hash.
- **Verified streaming:** received content can be verified incrementally rather than waiting for the complete file.
- **Range requests:** clients can request portions of a large blob and verify them against the root.
- **Outboard data:** the BLAKE3 tree information can be stored separately from the original blob bytes.
- **Resumable transfer:** verified chunks can be tracked and transferred without treating the entire file as one indivisible unit.
- **Fast validation:** Iroh's protocol design explicitly treats integrity validation as important and expects BLAKE3 verification to be fast enough not to become the bottleneck in most scenarios.
- **Protocol simplicity:** iroh-blobs deliberately does not attempt to be generic over arbitrary hash functions because its protocol makes extensive use of BLAKE3 and verified-streaming properties.

Sources:
- [Iroh: the new BLAKE3 hazmat API](https://www.iroh.computer/blog/blake3-hazmat-api)
- [iroh-blobs protocol goals and non-goals](https://docs.rs/iroh-blobs/latest/iroh_blobs/protocol/index.html)
- [Iroh: content discovery experiments](https://www.iroh.computer/blog/iroh-content-discovery)
- [Iroh: the road to 1.0](https://www.iroh.computer/blog/the-road-to-iroh-1-0)
- [BLAKE3 specification: verified streaming](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.tex)

Iroh's design is not a finding that every application should use only BLAKE3. It is a deliberate optimization of a protocol around the properties of one hash function. Iroh's own DAG discussion describes how other identifiers can be mapped to BLAKE3 blobs and then independently verified at the application/IPLD layer.

### Extending the same pattern to IPFS Kubo and rust-ipfs

The same separation can be used with IPFS implementations, including Kubo and rust-ipfs, without requiring their blockstores or networking protocols to understand a new Multihash algorithm immediately.

The key is to distinguish the **native operational CID** from the **full pequalnpHash identity**:

1. **Operational CIDv1:** create a normal CIDv1 for the stored/transferred block using BLAKE3 as its Multihash. Kubo or rust-ipfs can use this identifier only where the specific implementation, version and configuration support BLAKE3 Multihashes. This support must be tested; it must not be assumed for stock builds.
2. **Full pequalnpHash CIDv1:** independently compute the selected H1/H2/H3 digest over the precisely defined content and preserve its complete CID, including its Multihash code and full digest, as secondary metadata.
3. **Authenticated association:** store a signed or otherwise authenticated record binding the operational BLAKE3 CID to the full pequalnpHash CID, along with the codec, byte length, hash profile/version and canonicalization rules.
4. **Later verification:** when requested, retrieve the content through its operational BLAKE3 CID, verify the received bytes using that BLAKE3 Multihash, then recompute H1/H2/H3 and compare the result with the preserved full pequalnpHash CID.

This gives existing IPFS stacks a familiar content-addressing key while retaining the richer identifier for future audits, migration or independent verification. The full pequalnpHash CID is not being used as the blockstore key in this arrangement; it is a durable secondary identity. That distinction avoids pretending that Kubo or rust-ipfs can validate an unfamiliar Multihash just because the CID is stored in metadata.

**Important implementation details:**

- CIDv1 is a container format; it does not make every Multihash code automatically supported by every implementation.
- BLAKE3 Multihash support must be checked in the exact Kubo/rust-ipfs version, including block verification, blockstore keys, DAG traversal, Bitswap, gateways and CAR import/export. If unsupported, use a supported BLAKE3 integration or a separate application-level index rather than silently substituting another hash.
- Both CIDs must refer to the same explicitly defined bytes and codec semantics. A raw-block CID and a UnixFS root CID identify different layers of a DAG and must not be conflated.
- The association record must be authenticated or anchored in a trusted manifest. Otherwise an attacker could replace the secondary pequalnpHash CID while leaving the valid BLAKE3-addressed block untouched.
- Preserve the complete pequalnpHash CID byte-for-byte, not merely its digest string. Its version, codec, Multihash code and digest length are part of its identity.
- This design does not make the full pequalnpHash digest incrementally verifiable through BLAKE3/Bao proofs. Full H1/H2/H3 verification still requires the complete relevant payload unless a separate proof construction is designed.

This is therefore a practical compatibility strategy for Kubo and rust-ipfs, not a claim that either project already supports pequalnpHash natively. A later implementation could add native Multihash support and use the full pequalnpHash CID directly, but that is a separate integration project with its own interoperability tests.

### Recommended pequalnpHash + Iroh architecture

Do not try to force H1/H2/H3 directly into iroh-blobs' existing BLAKE3 protocol.

A cleaner layered design is:

1. **Transport/storage blob key:** BLAKE3, so existing iroh-blobs can transfer, resume, range-fetch and incrementally verify data.
2. **Application identity:** pequalnpHash H1/H2/H3 over a precisely specified payload or canonical block representation.
3. **Binding record:** a signed or otherwise authenticated mapping from the pequalnpHash identifier to the BLAKE3 blob hash, plus size, content type, profile/version and any required metadata.
4. **Verification:** after receiving the BLAKE3-verified blob, independently compute the requested pequalnpHash variant and compare it with the authenticated application identifier.

The mapping must be authenticated. Never trust an unverified peer to tell you that an arbitrary BLAKE3 blob corresponds to a pequalnpHash CID. A malicious peer could otherwise substitute a mapping even though the blob itself is correctly BLAKE3-addressed.

This approach keeps Iroh's efficient transfer protocol intact while allowing applications to experiment with different content identifiers. It does mean the pequalnpHash identity is checked after the complete relevant payload is available, unless a separate incremental proof system is developed.

## 🌈 Planning 5–10 years ahead

A 5–10 year horizon is a planning scenario, not a reliable prediction of CPU throughput or cryptanalytic progress.

Likely engineering considerations:
- More devices may have wider SIMD and more heterogeneous compute resources, but low-power devices will remain important.
- Parallel hashing can benefit from more cores only when the workload is large enough and the memory subsystem can feed them.
- Storage and network speeds may improve, but application workloads and data volumes will also grow.
- Mobile, IoT and embedded systems may not benefit from desktop/server CPU trends.
- Software implementations and compiler optimizations can change the relative ranking of algorithms.
- Cryptanalytic advances could change which algorithms or compositions are acceptable; raw digest length cannot forecast that.

A faster future CPU may make the absolute time difference less noticeable, but it does not erase the relative work of computing multiple independent digests. If all components process the entire file, the design still performs multiple component computations.

For long-lived content, versioning and migration matter more than guessing which hash will dominate in 2034–2036. Preserve algorithm identifiers, canonical framing, test vectors and a migration strategy. Do not silently redefine a Multihash code or change a variant's component order.

## 🌈 Security: what the three output lengths do and do not mean

The output sizes are:
- H1: 512 bits.
- H2: 1,280 bits.
- H3: 1,792 bits.

They are not security-strength ratings.

For an ideal n-bit digest, generic collision search has a birthday scale near 2^(n/2), while generic preimage search has a scale near 2^n. Those idealized bounds cannot simply be assigned to a concatenation of real hash functions. The composition needs a dedicated analysis of collision, preimage, second-preimage, multi-target, structural, implementation and quantum attacks.

In particular:
- BLAKE3-256's output remains 256 bits; appending another digest does not turn BLAKE3 itself into a 512-bit primitive.
- H2/H3 have longer encodings, but no proof says their effective security equals their total output length.
- The algorithms are not independent merely because their names differ; composition analysis must consider shared design lineage and attack models.
- Quantum search changes generic search bounds, but a longer digest does not itself establish post-quantum security.
- Hashes do not provide authorship authentication, freshness or authorization.

The official BLAKE3 implementation notes that outputs longer than its default 256 bits do not provide additional security for BLAKE3's stated output-security claims. pequalnpHash's additional component outputs are separate algorithms, not a longer BLAKE3 output. Their composition still needs independent review.

Reference: [BLAKE3 security notes](https://github.com/BLAKE3-team/BLAKE3/blob/master/c/README.md).

## 🌈 Benchmark plan: measure before choosing defaults

Create a reproducible Rust benchmark suite that compares:

- BLAKE3-256 alone as the baseline.
- Skein-256-256, Skein-512-512, Skein-1024-1024 and SHA3-512 individually.
- pequalnpHash H1, H2 and H3 using the current sequential implementation.
- A future component-parallel implementation, if added.
- Single-thread and multi-thread BLAKE3 where supported.

### Payload sizes

Include:
- 0 B and 1 B;
- 16 B, 64 B and 256 B;
- 1 KiB and 4 KiB;
- 16 KiB and 64 KiB;
- 256 KiB and 1 MiB;
- 16 MiB, 256 MiB and 1 GiB.

Also benchmark batches of many tiny independent files, not just one concatenated input. Include UnixFS-like block sizes and metadata-heavy cases.

### Metrics

Record:
- median and p95 latency;
- MiB/s or GiB/s throughput;
- CPU time and cycles/byte where available;
- CPU utilization and number of threads;
- allocations and peak resident memory;
- energy per GiB on supported hardware;
- output/CID size;
- compiler, Rust version, dependency versions, CPU model, OS and enabled CPU features.

Run release builds, warm up consistently, use multiple samples, and publish raw results and reproduction commands. Do not compare a parallel BLAKE3 command-line tool with a single-threaded pequalnpHash library call and present the result as an algorithm-only comparison.

### Hardware matrix

At minimum:
- modern x86-64 desktop/server with AVX2 or AVX-512 where available;
- ARM64 desktop/server;
- mobile ARM64 device;
- a lower-power ARM board;
- WASM runtime in a browser or server environment.

The benchmark report should identify hardware-specific results and avoid a single universal winner.

## 🌈 Decision matrix

| Workload | Initial candidate | Reason |
|---|---|---|
| Tiny messages / high object count | H1 | Smallest output and only two components |
| General experimental content addressing | H1 | Most conservative cost profile among the three |
| Large files where extra algorithm diversity is explicitly desired | Benchmark H1/H2/H3 | All components process the complete payload; actual throughput decides |
| Archival metadata where CID size is secondary | H2 or H3, experimentally | Larger outputs may suit research use, but do not imply a proven security level |
| Iroh blob transfer and verified range streaming | Native BLAKE3 transport + pequalnpHash application identity | Preserves Bao/iroh-blobs compatibility |
| Kubo/IPFS UnixFS | Benchmark and test each variant | Larger Multihashes increase per-block link and index overhead; custom Kubo support is still required |

## 🌈 Conclusions

1. H1 is the sensible first performance candidate, not a cryptographically proven winner.
2. H2 and H3 need explicit use cases to justify their additional full-input hashing and larger identifiers.
3. Tiny-object workloads are sensitive to setup, allocation, CID size and database metadata.
4. Large-file workloads need sustained throughput, memory-bandwidth and energy measurements.
5. Iroh's BLAKE3 choice is tightly coupled to verified streaming and range proofs, not merely raw digest speed.
6. The most practical Iroh integration is likely a BLAKE3 transport identity plus a separately authenticated pequalnpHash application identity.
7. A 5–10 year forecast should guide portability and migration planning, not pretend to predict future benchmark numbers.
8. No variant should be advertised as post-quantum secure or assigned a security strength equal to its output length without independent cryptanalysis.

**Bottom line:** pequalnpHash can be an additional content-identity layer without replacing BLAKE3 in systems whose transfer protocol depends on BLAKE3's tree proofs. First benchmark the three variants, then choose defaults based on measured cost and a clearly stated threat model.
