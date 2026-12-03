# Public alpha release notes (DRAFT, not released)

Version: to be decided by the maintainer. `Cargo.toml` currently reads 0.1.0; a pre-release tag such as `v0.1.0-alpha.1` requires the workspace version to match (see the release workflow).

## What this is

An experimental Rust verifier and CLI for checking that declared semantic properties of a record survive a transformation. It is an early research prototype, not a standard and not production-ready.

## Included

- `meaningproof verify` with identity, monetary and quantity rules; exact decimal arithmetic; strict JSON parsing; deterministic reports; explicit PASS, FAIL, INDETERMINATE and ERROR outcomes with documented aggregation.
- Reports redact input values by default.
- Synthetic finance and supply-chain examples and a test suite (unit, integration, property-based and adversarial tests).
- Governance, contribution, security and testing-program documents.

## Not included

A protocol specification, conformance suite, signatures or proofs, GTIN or GS1 validation, a unit registry, batch execution, other input formats, any AI component, any independent implementation.

## Known limitations

See README and `docs/design/MVP_CONTRACT_AND_REPORT.md`. Tested on synthetic data only. Correctness depends on the contract; expected results in the tests were written by the original author and have not been independently reviewed.

## Verification status at the time of writing

Recorded in the maintainer's report: formatting, lints, tests and the declared minimum Rust version were run locally on macOS. Continuous integration, dependency advisory scanning in CI, CodeQL and the release workflow have not yet run on GitHub.

## How to help

Submit test cases, challenge the rule semantics, review expected outcomes, report where existing tools already solve this. See CONTRIBUTING.md.
