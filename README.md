# MeaningProof

An open, interoperable protocol and reference implementation for verifying that semantic meaning, critical invariants, relationships and evidence remain intact across data transformations.

Structural validation shows that data is well-formed. MeaningProof is intended to show that its meaning was preserved, and to produce portable proofs that a third party can verify without contacting the party that generated them.

## Status

**Pre-implementation.** This repository currently contains only foundational project documents. No protocol specification, schema, or code has been published yet. Nothing described below should be read as an implemented capability.

| Area | Status |
|---|---|
| Protocol specification | Planned |
| Semantic Contract schema | Planned |
| Rust reference implementation | Planned |
| Proof bundle format | Planned |
| Conformance test vectors | Planned |
| Merkle / blockchain anchoring (optional) | Planned |
| SDKs (TypeScript first) | Planned |

## Design principles

- **Protocol first.** The specification is independent of any implementation; compatibility is defined by the specification and published test vectors.
- **Independent verification.** A proof must be verifiable offline, without a central server.
- **Vendor independence.** No mandatory cloud provider, database, blockchain, token, subscription or proprietary registry.
- **Deterministic results.** The same inputs, contract and policy yield the same result. Uncertainty is never reported as PASS.
- **Cryptographic agility.** Algorithms are selected through an explicit registry; established, reviewed implementations only.
- **Privacy by design.** Raw sensitive data is not placed on public chains.

## Limits of the claims

A hash, signature or blockchain anchor does not establish that the underlying data is true. A valid signature does not establish that the signer is trusted. MeaningProof is concerned with whether a declared semantic contract was preserved across a transformation.

## Documentation

- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Roadmap](docs/ROADMAP.md)
- [Versioning policy](VERSIONING.md)
- [Release policy](docs/RELEASE_POLICY.md)
- [Repository governance](docs/GOVERNANCE.md)
- [Changelog](CHANGELOG.md)

## License

Source code is licensed under the [Apache License 2.0](LICENSE). Licensing and patent terms for the protocol specification are to be decided through project governance and legal review.
