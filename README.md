# 🌈 pequalnpHash

In case "P = NP" and we are all screwed, let's make at least the hashes safe!

> **Research project:** experimental hash cascades and integrity envelopes. Not a reviewed cryptographic standard and not production-ready.

## 🌈 Design documents

- [Design specification](docs/SPECIFICATION.md): cascades, exact variants, four operation modes, envelope framing, API expectations, and validation plan.
- [Threat model](docs/THREAT_MODEL.md): collision/preimage distinctions, cascade limitations, salt/nonce semantics, historical substitution, and adversarial tests.

## 🌈 Initial constructions

- **pequalnpHash1:** SHA3-512 → BLAKE3 XOF (64-byte output).
- **pequalnpHash2:** Keccak-512 → SHA3-512 → BLAKE3 XOF (64-byte output).

Both are proposals pending implementation and cryptographic analysis. Keccak-512 and SHA3-512 share Keccak-f[1600]; do not count them as independent primitives. A 512-bit BLAKE3 XOF output is a 512-bit digest representation, not a claim of 512-bit internal security.

## 🌈 Operation modes

The design specifies four modes for both cascades:

1. `deterministic`
2. `salted`
3. `nonce`
4. `salt_nonce`

Salt and nonce are distinct public metadata fields with different semantics. Neither provides authentication or replay protection by itself.

## 🌈 Status

Documentation and design only. No implementation, test vectors, benchmarks, formal proof, or independent cryptographic review are claimed yet.

See the documents above before implementing or relying on the constructions.
