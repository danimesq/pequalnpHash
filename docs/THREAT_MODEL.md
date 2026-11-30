# 🌈 pequalnpHash threat model

> Research notes for an experimental parallel composition. No security certification or formal proof is implied.

## Construction

Every component hashes the same canonical framed input independently:
- H1 = BLAKE3-256 || Skein-256-256
- H2 = BLAKE3-256 || Skein-512-512 || SHA3-512
- H3 = BLAKE3-256 || SHA3-512 || Skein-1024-1024

The complete digest is unseparated concatenation. A collision in the complete output requires equality of every component output. This is not a quantified security proof. Do not add component output lengths or nominal strengths. Multi-collision, multi-target, quantum, related-input, and implementation attacks need separate analysis.

## Threats and goals

Assume attackers can choose inputs, request chosen-input digests, know algorithms and public metadata, submit malformed envelopes, attempt collision/preimage/second-preimage attacks, exploit parser differences, and replace unsigned records.

Collision resistance, preimage resistance, second-preimage resistance, authenticity, freshness, and historical integrity are distinct properties. An unkeyed hash does not authenticate a producer. A nonce alone does not prevent replay. Historical integrity needs signatures or authenticated append-only witnessed checkpoints.

## Salt and nonce

Salt is normally random and public, differentiates otherwise identical frames, and must be retained for verification. Nonce is caller-supplied and should be unique within a defined scope. The implementation cannot claim uniqueness unless it enforces it. Neither provides authenticity or secrecy.

Encode them as distinct length-delimited fields. Never use fast pequalnpHash as a password KDF; use Argon2id or another dedicated password hashing scheme.

## Format confusion

Raw output starts with literal ASCII `24x1`, `24x2`, or `24x3`. This prefix is not hashed and is absent from Multihash. Multihash contains the custom composition code, digest length, and full concatenated digest.

Reject unknown codes, overlong/non-canonical varints, wrong lengths, truncated data, unknown modes/versions, and inconsistent salt/nonce fields.

## Historical substitution

If a record contains only payload and unkeyed digest, an attacker who can replace both can calculate a new digest. Hashing alone cannot establish which record was historically authorized. Mitigate with signatures over canonical frames/digests, authenticated signer-key policy, append-only transparency logs, independently witnessed Merkle checkpoints, and sequence/freshness policy.

## Adversarial tests

| Test | Expected result |
|---|---|
| Unknown variant/code/version | Reject |
| Wrong digest length | Reject |
| Non-canonical varint or truncated data | Reject |
| Mode/field mismatch | Reject |
| Repeat deterministic request | Same digest |
| Change salt/nonce | Different framed input |
| Reorder components | Test fails |
| Include raw marker in Multihash | Test fails |
| Compare only truncated digest | Test fails |
| Replace unsigned payload and digest | Demonstrate hashing alone cannot prove history |

## Release gate

No secure, quantum-resistant, or production-ready claim until independent vector reproduction, dependency audit, interoperable framing, documented analysis of the exact composition, and external cryptographic review.
