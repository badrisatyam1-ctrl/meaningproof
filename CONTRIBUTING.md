# Contributing

MeaningProof is an experimental public alpha with one maintainer. Contributions are welcome, including criticism of its claims and design. Be aware that the project has no external users yet and that normative behavior is still changing.

Read [GOVERNANCE.md](GOVERNANCE.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first.

## Ways to take part

| Area | Examples | Where it is described |
|---|---|---|
| A. Core development | Bug fixes, error handling, performance measurements | Issues labelled `core` |
| B. Open testing and conformance | Test cases, adversarial inputs, expected-outcome review | [docs/community/TESTING_PROGRAM.md](docs/community/TESTING_PROGRAM.md) |
| C. Semantic protocol research | Rule semantics, standards analysis, format proposals | Protocol proposals |
| D. Supply-chain domain research | Real-world product data issues, mappings, unit practice | [docs/validation/SUPPLY_CHAIN_USE_CASE.md](docs/validation/SUPPLY_CHAIN_USE_CASE.md) |
| E. AI semantic verification research | Research notes and evaluation designs; no implementation yet | [docs/research/AI_SEMANTIC_VERIFICATION.md](docs/research/AI_SEMANTIC_VERIFICATION.md) |

Details and boundaries are in [docs/community/COMMUNITY_GUIDE.md](docs/community/COMMUNITY_GUIDE.md).

## Workflow

1. Search existing issues. Open one (bug, feature, protocol proposal or test case) before substantial work, so scope can be agreed.
2. Fork the repository and create a branch from `main`.
3. Make a focused change with tests. Keep documentation accurate: do not describe planned work as implemented.
4. Run locally: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`. The minimum supported Rust version is stated in `Cargo.toml`.
5. Commit with a sign-off: `git commit -s`. Each commit needs a `Signed-off-by: Name <email>` line.
6. Open a pull request against `main` and complete the template. Automated checks run; code owners review.
7. A maintainer merges after required checks pass and the required approval is given. Contributors never merge or release their own changes to protected branches.

Do not push to `main` and do not open pull requests from privileged workflows. The `main` branch is intended to accept changes only through pull requests (a repository setting, see the governance document).

## Sign-off (Developer Certificate of Origin)

By adding `Signed-off-by`, you certify the [Developer Certificate of Origin 1.1](https://developercertificate.org/): you wrote the change or have the right to submit it under the project license. The project does not require a Contributor License Agreement. The sign-off records your statement; it does not verify your identity. Signed commits (GPG or SSH) are welcome but not required.

Contributions are licensed under the Apache License 2.0. Contributors keep their copyright. Use of automated code generation tools is allowed if you review the result, understand it, and can certify the sign-off yourself.

## Rules for changes

- No unreviewed changes to normative behavior. Changes to outcomes, exit codes, reason codes, report fields, contract format or rule semantics need an accepted issue or protocol proposal, tests and documentation.
- No duplicate specifications, schemas, fixtures or competing documents for the same topic. Extend the existing one.
- Expected test results must come from written rules or independent sources, not from running the tool and copying the output.
- No real customer data, personal data, secrets or confidential material anywhere in the repository, including tests and examples.
- Keep dependencies minimal. A new dependency needs a stated reason, a license and advisory check, and a lockfile update.
- Be precise about status: Implemented, Experimental, Designed, Planned, Unsupported.

Pull request classes, approvals and security requirements for contributors and reviewers: [docs/security/PR_GOVERNANCE_POLICY.md](docs/security/PR_GOVERNANCE_POLICY.md) and [docs/security/CONTRIBUTION_SECURITY_STANDARD.md](docs/security/CONTRIBUTION_SECURITY_STANDARD.md).

Vulnerabilities go through the private process in [SECURITY.md](SECURITY.md), not through issues.

## Commit messages

Commit messages use simple, natural, professional English that a global team can read easily.

- Use the format `<Action> <specific subject>`, for example `Add versioning policy` or `Fix schema validation`.
- Describe what actually changed in that commit. Do not overstate its scope.
- Use a consistent, sentence-style capitalization and no trailing period.
- Avoid vague messages such as "Updates", "Improvements", "Various changes" or "Work in progress".
- Avoid promotional wording and unnecessary jargon.
- Do not mention authoring tools or add automated attribution or co-author lines. Commits are authored by the human contributor who is responsible for them.

Good: `Add conformance tests`, `Update compatibility requirements`, `Improve error handling`.
Not acceptable: `Miscellaneous updates`, `Enhance multiple components with advanced improvements`.
