# 🌈 pequalnpHash: Design Specification

> Status: **proposal / research specification**. This document records the design discussed on 2026-11-29/30. It is not a claim of cryptographic review, standardization, or production readiness.

## 🌈 1. Purpose and scope

`pequalnpHash` is an experimental family of deterministic hash cascades with an explicit input envelope. Its motivating idea is defense in depth: an output is produced by applying multiple hash functions in sequence, so each stage consumes the previous stage's digest.

The project name is a playful reference to the open P-versus-NP question. It does **not** claim that P = NP, solve that problem, or provide a proof of post-quantum security.

The initial scope is content hashing and integrity identifiers. Hashing alone does not provide identity, authorization, authenticity, confidentiality, replay prevention, or proof of when content existed.

## 🌈 2. Terminology

- **Hash cascade:** a composition in which the output of one hash is the input to the next.
- **Salt:** a public, normally random per-record value used to make otherwise identical inputs hash differently. It need not be secret.
- **Nonce:** a value intended to be unique within a defined scope. It is not interchangeable with a salt and is not automatically secret.
- **Context/domain:** an explicit label that separates uses of the construction (for example, content identifiers versus manifest digests).
- **Integrity envelope:** the canonical, unambiguous encoding of version, construction, mode, context, optional salt/nonce, and payload.

## 🌈 3. Initial cascades

All algorithm names below identify exact variants, not interchangeable family labels.

### 🌈 3.1 pequalnpHash1

```text
message
  -> SHA3-512
  -> BLAKE3 XOF, 64 output bytes
  -> 512-bit result
```

Mathematically:

`H1(M) = BLAKE3_XOF_512(SHA3-512(M))`

### 🌈 3.2 pequalnpHash2

```text
message
  -> Keccak-512
  -> SHA3-512
  -> BLAKE3 XOF, 64 output bytes
  -> 512-bit result
```

Mathematically:

`H2(M) = BLAKE3_XOF_512(SHA3-512(Keccak-512(M)))`

**Important distinction:** Keccak-512 and SHA3-512 both use Keccak-f[1600], but they are distinct standardized/legacy constructions with different domain-separation/padding suffixes. They are not independent primitives. Their sequential use must not be described as two independent security barriers.

### 🌈 3.3 Output size is not security strength

BLAKE3 supports extendable output. Requesting 64 bytes gives a 512-bit output representation; it does not turn BLAKE3 into a primitive with 512-bit internal security.

A 512-bit digest has a generic classical birthday collision scale of approximately 256 bits, assuming ideal behavior. A 256-bit digest has a generic classical birthday collision scale of approximately 128 bits. These are generic bounds, not proofs about a composed construction.

Do not add the nominal security strengths of cascade stages. The security of a cascade depends on the property being analyzed, the exact composition, and the assumptions for every stage. No formal proof currently accompanies these proposals.

## 🌈 4. Four operation modes

Both cascades are intended to support all four modes through a common envelope.

| Mode | Salt | Nonce | Intended semantics |
|---|---|---|---|
| `deterministic` | absent | absent | Same canonical input and context produce the same digest |
| `salted` | present | absent | Random/public salt differentiates records and discourages precomputed cross-record work |
| `nonce` | absent | present | Caller supplies a unique value within a documented scope |
| `salt_nonce` | present | present | Both values are included and independently validated |

### 🌈 4.1 Deterministic mode

No salt or nonce is included. Suitable for stable content addressing and reproducible identifiers.

### 🌈 4.2 Salt mode

Generate a cryptographically secure random salt, store it with the envelope, and include it in the canonical preimage. The salt is public and must be retained to recompute the digest.

A salt does not make a fast hash suitable for password storage. Passwords must use a dedicated password hashing/KDF scheme such as Argon2id, with its parameters and salt stored as part of the password-verifier record. A fast pequalnpHash cascade must not replace that KDF.

### 🌈 4.3 Nonce mode

The caller supplies a nonce and is responsible for uniqueness in the documented scope. The API must not silently claim uniqueness if it cannot enforce it. A nonce is not a substitute for a key, MAC, signature, or authenticated-encryption nonce discipline.

For a plain unkeyed digest, a nonce simply changes the hashed input. It does not authenticate the producer or prevent replay by itself.

### 🌈 4.4 Salt + nonce mode

Both values are encoded as separate typed fields. Do not concatenate ambiguous variable-length strings. The envelope records both values and their lengths.

## 🌈 5. Canonical input framing and domain separation

Never hash an ambiguous string concatenation of metadata and payload. Define a canonical, versioned, length-delimited binary encoding.

The logical fields are:

- fixed protocol identifier: `pequalnpHash`
- envelope format version
- cascade identifier (`pequalnpHash1` or `pequalnpHash2`)
- operation mode
- domain/context identifier
- salt length and salt bytes, if present
- nonce length and nonce bytes, if present
- payload length and payload bytes

Every field must have an unambiguous encoding, fixed byte order for integers, explicit lengths, and documented maximum sizes. Unknown versions, modes, algorithms, or malformed lengths must fail closed.

The cascade operates on the canonical envelope bytes, not on an ad hoc string rendering. A future implementation may define a compact binary format, but it must publish test vectors before claiming interoperability.

## 🌈 6. Integrity envelope and historical substitution

A digest alone cannot prove who created content, when it existed, or whether a presented digest is authorized as a historical record.

The envelope should bind the digest to its protocol version, cascade, mode, and context. This prevents cross-context and cross-version confusion when implemented correctly, but does not by itself prevent an attacker from replacing an unsigned record and its digest together.

For stronger historical integrity, integrate with one or more of:

- digital signatures over the canonical envelope and digest;
- append-only transparency logs with independently witnessed checkpoints;
- Merkle trees with authenticated roots;
- trusted timestamping or externally anchored checkpoints;
- explicit version and provenance policies.

If an attacker can replace both a record and its unsigned digest, a hash comparison alone cannot detect the substitution.

## 🌈 7. API and serialization expectations

A future API should make mode selection explicit rather than infer it from nullable fields. Conceptual shape:

```text
HashRequest {
  cascade: PequalnpHash1 | PequalnpHash2,
  mode: Deterministic | Salted | Nonce | SaltNonce,
  context: bytes,
  salt: optional bytes,
  nonce: optional bytes,
  payload: bytes
}

HashEnvelope {
  format_version: integer,
  cascade: identifier,
  mode: identifier,
  context: bytes,
  salt: optional bytes,
  nonce: optional bytes,
  digest: exactly 64 bytes
}
```

The implementation must validate that fields match the selected mode:
- deterministic: neither salt nor nonce;
- salted: salt only;
- nonce: nonce only;
- salt_nonce: both.

The envelope must preserve the salt/nonce so verification can reconstruct the exact preimage. A verifier must not regenerate them.

## 🌈 8. Test and validation plan

Before production use, provide:

1. Published test vectors for both cascades and all four modes.
2. Tests for empty input, binary input, arbitrary Unicode encoded as UTF-8, long inputs, and boundary lengths.
3. Tests for malformed envelopes, unknown versions, invalid mode/field combinations, and truncated data.
4. Cross-implementation interoperability tests.
5. Tests confirming deterministic repeatability and that distinct salts/nonces alter the preimage.
6. Fault-injection tests using deliberately weak toy hashes to demonstrate what a cascade does and does not protect against.
7. Benchmarks with input sizes and hardware/compiler details.
8. Dependency/version auditing and reproducible builds.

A toy collision test demonstrates API behavior only; it is not evidence that the real construction resists cryptanalysis.

## 🌈 9. Non-goals and cautions

- Not a password hashing algorithm.
- Not a MAC, signature, authenticated encryption scheme, or key derivation function.
- Not proof against quantum computers.
- Not a claim that cascading hashes adds their bit strengths.
- Not a claim that breaking one stage necessarily means the whole construction is safe, or that every attack must independently break every stage.
- Not a replacement for authenticated historical logs.
- Not production-ready until reviewed and analyzed by cryptographers.

## 🌈 10. Open design questions

- Exact binary envelope encoding and maximum field sizes.
- Whether context identifiers are registered constants or caller-provided bytes.
- Whether salt generation is library-managed, caller-managed, or both.
- Nonce uniqueness scope and whether an optional stateful nonce manager belongs in the library.
- Whether output length is fixed at 64 bytes in v1 or configurable with a strict profile.
- Formal security analysis for collision, preimage, second-preimage, and chosen-input attacks on each cascade.
- Whether future versions should include a structurally distinct third primitive; adding more stages must be justified by analysis, not by algorithm count.
