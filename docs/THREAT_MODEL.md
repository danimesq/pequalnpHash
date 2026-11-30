# 🌈 pequalnpHash: Threat Model and Security Notes

> Status: research notes for an experimental design. No security certification or formal proof is implied.

## 🌈 1. Assets

- Integrity of payload-to-digest mapping.
- Unambiguous interpretation of the selected cascade and operation mode.
- Reproducible verification of stored envelopes.
- Resistance to cross-protocol, cross-version, and cross-context confusion.
- Historical provenance when combined with authenticated external mechanisms.

## 🌈 2. Adversary capabilities

Assume an attacker may:
- choose arbitrary payloads;
- request hashes for chosen payloads;
- know all algorithms, formats, salts, nonces, and public metadata;
- attempt collision, preimage, and second-preimage attacks;
- submit malformed or ambiguous envelopes;
- attempt to substitute an old valid digest, a new payload, or an entire unsigned record;
- exploit implementation bugs, parser differences, or inconsistent canonicalization.

Do not assume secrecy of the construction, salt, nonce, or digest.

## 🌈 3. Security properties are distinct

- **Collision resistance:** difficulty finding any two distinct inputs with the same digest.
- **Preimage resistance:** difficulty finding an input for a given digest.
- **Second-preimage resistance:** difficulty finding a different input matching a specified existing input's digest.
- **Authenticity:** assurance that a trusted party created or approved a record. An unkeyed hash does not provide this.
- **Freshness/replay protection:** assurance that a record is current or has not been replayed. A nonce field alone does not provide this unless a verifier enforces state and policy.
- **Historical integrity:** assurance that a previously accepted record was not silently replaced. This requires authenticated checkpoints, signatures, or an append-only witnessed system.

## 🌈 4. What a cascade does and does not guarantee

For a cascade `H_outer(H_inner(M))`, a collision in the inner function for two messages propagates to the outer function because the inner digests are equal. Therefore, an inner collision can become a final collision without attacking the outer primitive's collision resistance.

Conversely, an attacker targeting a collision in the final output may face the outer function's collision problem, but a rigorous statement depends on the exact construction and attack model. It is incorrect to claim categorically that every attacker must break every stage independently.

A weakness in one stage does not automatically imply total compromise for every property, but neither does the presence of multiple stages guarantee that another stage will rescue the construction. Analyze each property separately.

The use of Keccak-512 followed by SHA3-512 has limited structural diversity: both rely on Keccak-f[1600]. Their domain suffixes and output constructions differ, but they share a permutation family.

## 🌈 5. Output length and generic bounds

For an ideal n-bit digest:
- classical generic collision work is approximately (2^{n/2});
- classical generic preimage work is approximately (2^n);
- Grover-style quantum search changes generic preimage estimates, commonly to approximately (2^{n/2}) oracle work under idealized assumptions.

Quantum collision algorithms have model-dependent complexities; do not use one universal n/3 figure as a guarantee.

BLAKE3's XOF can emit 64 bytes, but requesting 512 output bits does not imply 512-bit internal security. Output size, collision strength, preimage strength, and quantum security must be reported separately.

Do not add the nominal strengths of cascade components. Any claimed security level needs a proof or conservative analysis of the exact composition.

## 🌈 6. Salt and nonce semantics

Salt:
- normally random and public;
- stored with the envelope;
- makes equal payloads produce different envelope digests when salts differ;
- does not authenticate data or stop replay;
- does not make a fast hash suitable for password storage.

Nonce:
- uniqueness is a protocol property, not something an unkeyed hash can guarantee;
- must have a defined scope and caller/implementation responsibility;
- should be stored and included in the envelope for verification;
- does not by itself provide authenticity, secrecy, or replay protection.

Salt and nonce must be separate typed fields with explicit lengths. Never silently treat one as the other.

## 🌈 7. Historical valid-hash substitution

If a record contains only `payload + digest`, an attacker able to replace both may calculate a new digest for the replacement payload. The hash cannot identify which record was historically authorized.

Mitigations include:
- signing the canonical envelope with a trusted signing key;
- verifying the signature against an authenticated public key and key-rotation policy;
- recording signed digests in append-only transparency logs;
- publishing and independently witnessing Merkle roots/checkpoints;
- applying freshness and sequence policies at the verifier.

A prior valid digest should only be accepted where its signature, context, version, sequence, and provenance policy all match the expected record.

## 🌈 8. Passwords and secrets

Do not use pequalnpHash1/2 as password verifiers. Use Argon2id or another appropriately selected password hashing scheme, with a unique salt and stored parameters. A nonce mode is not a substitute for password KDF cost parameters.

Do not pass secret keys into this unkeyed hash API expecting authentication. Use a standardized MAC (such as HMAC) or a suitable keyed construction where authentication is required.

## 🌈 9. Adversarial test matrix

| Test | Expected behavior |
|---|---|
| Unknown cascade/version | Reject |
| Mode says salted but salt absent | Reject |
| Deterministic mode includes nonce | Reject |
| Length prefix inconsistent with payload | Reject |
| Same deterministic request repeated | Same digest |
| Same payload, distinct salts | Different envelope preimages; digest difference expected |
| Same payload, distinct nonces | Different envelope preimages; digest difference expected |
| Wrong context | Verification fails |
| Wrong cascade identifier | Verification fails |
| Truncated digest | Reject |
| Toy inner-hash collision | Demonstrate propagation through outer stage |
| Replaced unsigned payload and digest | Demonstrate that bare hashing cannot detect authorized-history substitution |
| Invalid signature/checkpoint | Reject when authenticated history mode is used |

## 🌈 10. Release gate

Do not describe the implementation as secure, quantum-resistant, or production-ready until:
- exact algorithms and envelope encoding are fixed;
- test vectors are independently reproduced;
- dependency implementations are audited;
- security claims are reviewed by qualified cryptographers;
- the cascade has a documented analysis for the intended use cases.
