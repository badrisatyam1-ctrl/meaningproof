# Roadmap

Direction: validate the problem and a small verifier before building a protocol ecosystem.

## Done (unreleased)

- Initial wedge selected: supply-chain product data (founder decision). Aggregation policy, default redaction and MSRV fixed; SQL and dbt-audit-helper comparison executed on synthetic data.

- Rust MVP verifier for identity, monetary and quantity rules; finance examples; tests. See [MVP design](design/MVP_CONTRACT_AND_REPORT.md).
- Competitive capability matrix (partly executed, partly documentation review). See [validation](validation/COMPETITIVE_MATRIX.md).

## Public alpha preparation (local, uncommitted)

Repository governance, security and CI workflows are written but have not run on GitHub. Publication requires explicit owner approval and the GitHub settings in [governance/GITHUB_SETTINGS_CHECKLIST.md](governance/GITHUB_SETTINGS_CHECKLIST.md).

## Next (validation)

1. Interviews with 8 to 10 supply-chain practitioners using the [interview guide](validation/INTERVIEW_GUIDE.md) and [findings template](validation/INTERVIEW_FINDINGS_TEMPLATE.md).
2. One ERP-to-PIM pilot on sanitized real record pairs with a partner's consent (needs a driver script and a JSON conversion agreed with the partner).
3. Decide against the [continue, refine, pivot and stop criteria](validation/MVP_ACCEPTANCE_AND_PILOT.md).
4. Independent review of rule semantics and expected outcomes.

## Planned only if validation supports it

4. Decide the unit strategy (established UCUM implementation versus declared factors) and ISO 4217 handling.
5. Fingerprints and a portable proof format, evaluating in-toto and SCITT before defining anything new.
6. Published protocol specification, conformance vectors and runner.
7. Independent TypeScript verifier validated against shared vectors.
8. Merkle construction and optional anchoring.

No item in the second list is implemented.
