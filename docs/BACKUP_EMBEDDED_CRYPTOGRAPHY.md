# Backup-embedded cryptography

**Status:** shared architectural philosophy for pequalnpHash and pequalnpSign. This is a design rationale, not a cryptographic standard or security proof.

## Core idea

**Backup-embedded cryptography** means embedding multiple independently verifiable cryptographic representations of the same underlying artifact or statement, so that trust does not rest on one algorithm alone.

The word *backup* describes cryptographic diversity and continuity, not a promise that every component is interchangeable or that a compromised component can be made trustworthy again. The embedded components must be independently identifiable, unambiguously framed, bound to the same content and context, and evaluated under an explicit policy.

The family has two complementary projects:

- **pequalnpHash — integrity and content identity.** Compute multiple independent hash outputs over the same precisely framed input and preserve the complete composition. If one hash construction later becomes unsuitable, the other component digests may still provide useful comparison evidence, provided their own security assumptions hold.
- **pequalnpSign — authenticity and authorization evidence.** Compose multiple independent native digital signatures over the same exact artifact and context into one framed representation. If one signature scheme is compromised, surviving independent schemes may still provide verification evidence, provided the verifier enforces the required policy and the remaining schemes, keys and implementations remain secure.

Hashes do not authenticate authorship. Signatures do not replace content hashing. The two projects complement one another rather than merge into one primitive.

## Why embed the backup?

A conventional migration strategy replaces an old algorithm with a newer one. That is necessary, but it may be insufficient for long-lived artifacts: old copies, mirrors, backups, release archives and offline systems can remain in circulation long after a cryptographic weakness is discovered.

Embedding multiple components at creation time can preserve independent evidence in the artifact itself. It can make later re-verification, migration and forensic comparison possible without relying exclusively on an external database or a single historical algorithm.

This is particularly relevant to software/OS distribution images, signed release manifests, archival records, content-addressed storage and long-lived datasets.

## Future-threat motivation: AI, quantum computing and P = NP

The projects consider a future in which cryptanalytic capabilities may change faster than software ecosystems can coordinate migrations:

- **Advanced AI** could accelerate cryptanalysis, vulnerability discovery, implementation auditing and attack automation. AI does not automatically break cryptography; its impact depends on capabilities and the underlying problem.
- **Cryptographically relevant quantum computers** would threaten important classical public-key systems. Shor's algorithm applies to factoring and discrete logarithms, affecting RSA and common elliptic-curve signature systems when a sufficiently capable fault-tolerant quantum computer exists. Quantum computing does not generically break every hash or every post-quantum scheme.
- **A hypothetical P = NP result** would have profound implications, but it must be stated carefully. P = NP says that every problem whose proposed solution can be verified in polynomial time can also be solved in polynomial time. It would not, by itself, prove that every cryptographic construction is practically broken. Practical consequences would depend on the algorithms, polynomial degrees, constants, reductions, problem formulations and whether efficient algorithms apply to the concrete assumptions used by a scheme.

The particularly severe hypothetical is not merely "P = NP" as a slogan, but P = NP accompanied by practical, efficient algorithms that solve the concrete hard problems on which deployed cryptographic constructions rely. In such a world, many current security assumptions could fail abruptly or become unreliable.

Backup-embedded cryptography is motivated by uncertainty of this kind: preserve multiple independent lines of cryptographic evidence instead of betting everything on one primitive or one mathematical assumption.

## What it can and cannot guarantee

The approach is useful only while at least one relevant independent component remains secure and correctly bound to the artifact.

It does **not** guarantee security if:
- all component algorithms are broken by the same advance;
- all relevant signing keys are compromised;
- components share a vulnerability, implementation defect or unsafe dependency;
- the framing, parser, canonicalization or verification policy is ambiguous or exploitable;
- a verifier silently ignores failed components or accepts a weaker subset;
- the original signer was malicious or authorized a harmful artifact.

More components do not automatically mean proportionally more security. Digest bit lengths and signature counts must not be added together as if they were a proven security-strength rating. Composition requires its own threat model and independent review.

## Design principles

1. **Independent assumptions:** prefer components with meaningfully different designs and security assumptions; diversity of names alone is not enough.
2. **Same subject:** every component must cover the same exact bytes or a rigorously defined canonical representation, including relevant context and domain separation.
3. **Unambiguous framing:** encode version, algorithm identifiers, lengths, component ordering and policy. Never rely on ambiguous raw concatenation.
4. **Fail closed:** verification must enforce the declared policy and must not silently downgrade.
5. **Long-term inspectability:** preserve algorithm identifiers, version information, timestamps/provenance where available, and enough metadata for future implementations to interpret the record.
6. **Migration without erasure:** new algorithms and attestations may be added through explicit versioned mechanisms, while historical evidence remains distinguishable from current trust decisions.
7. **No magical recovery:** once a component is compromised, its old output does not become secure again. Record the compromise status and rely only on surviving evidence under a documented policy.

## Relationship to the projects

- [pequalnpHash](https://github.com/danimesq/pequalnpHash) explores multi-hash content identity.
- [pequalnpSign](https://github.com/danimesq/pequalnpSign) explores composite digital signatures.

This document defines shared motivation and vocabulary only. Each project retains its own format, implementation, threat model, test vectors and security review requirements.
