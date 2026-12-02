# Versioning Policy

MeaningProof uses [Semantic Versioning 2.0.0](https://semver.org/): `MAJOR.MINOR.PATCH`.

## Rules

1. Every independently versioned component starts at `0.1.0`. This includes the platform, specifications, protocols, schemas, APIs, SDKs, infrastructure packages, shared libraries, conformance engines, interoperability modules and documentation specifications.
2. No component inherits another component's version. Each carries its own version identifier.
3. Breaking changes increment MAJOR. Backward-compatible functionality increments MINOR. Bug fixes increment PATCH. While MAJOR is `0`, the public interface is not considered stable, but breaking changes must still be recorded in the changelog.
4. Every published specification, schema, protocol and API carries an explicit version. Unversioned artefacts must not be published.
5. Every release has an immutable version identifier and release notes. A published version is never re-tagged or modified; corrections are issued as a new version.
6. Every independently versioned component maintains its own `CHANGELOG.md`, recording changes, compatibility and dependency requirements.
7. A component's entry in the registry below is added when the component is created, not before.

## Component version registry

This table is the central registry. Each component's own manifest or specification remains the source of truth for its version; the registry must be updated in the same change.

| Component | Type | Version | Status | Compatibility / dependencies |
|---|---|---|---|---|
| meaningproof (platform) | Platform | 0.1.0 | Baseline, no release | None defined |
| meaningproof-core | Rust crate | 0.1.0 | In development | Implements contract 0.1.0 and report 0.1.0 |
| meaningproof-cli | Rust crate (binary `meaningproof`) | 0.1.0 | In development | Depends on meaningproof-core 0.1.0 |
| semantic contract format | Data format | 0.1.0 | Draft, unstable (MAJOR 0) | Defined in docs/design/MVP_CONTRACT_AND_REPORT.md |
| verification report format | Data format | 0.1.0 | Draft, unstable (MAJOR 0) | Defined in docs/design/MVP_CONTRACT_AND_REPORT.md |

No other component exists yet. Further components will be registered at `0.1.0` when first created.

## Releases

See [docs/RELEASE_POLICY.md](docs/RELEASE_POLICY.md). No public release is authorized at this time.
