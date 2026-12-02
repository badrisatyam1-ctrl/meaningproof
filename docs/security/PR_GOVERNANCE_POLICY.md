# Pull request governance policy

Status: Designed. This policy describes the target process. It is not enforced until the repository settings in [the GitHub settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md) are applied and verified; as of 2026-12-02 `main` has no ruleset (see the [audit](CI_CD_FORENSIC_AUDIT.md)). Normative words (MUST, MUST NOT, SHOULD, MAY) are used as in RFC 2119 and RFC 8174. Contribution workflow and commit format stay in [CONTRIBUTING.md](../../CONTRIBUTING.md); decision rights stay in [GOVERNANCE.md](../../GOVERNANCE.md). This document adds the review and approval rules and does not repeat them.

## Principles

1. External contributors work only through forks and pull requests. Contributing never grants write, merge, bypass or release privileges.
2. The founder holds final authority over integration into `main`, normative behavior and releases ([GOVERNANCE.md](../../GOVERNANCE.md)). Until a maintainer group exists, "approval" below means approval by the founder.
3. A passing check is evidence, not authority. A green run MUST NOT replace review of the protected paths below.
4. Expected results in tests come from written rules or independent sources, never from copying the tool's output.

## Pull request classes and approval matrix

Every pull request MUST state one primary class in its description. A pull request that mixes a Class F or G change with other classes SHOULD be split.

| Class | Scope | Typical paths | Before merge | Approver |
|---|---|---|---|---|
| A. Documentation | Wording, links, examples in prose; no status or behavior claim changes | `docs/`, `README.md` (not `docs/security/`, `docs/governance/`) | Required checks green | Code owner |
| B. Tests and fixtures | New cases, adversarial inputs; no change to existing expected results | `crates/*/tests/`, `examples/` | Required checks green; expected results derived from written rules, with the rule cited; new fixtures synthetic | Code owner |
| C. Behavior-preserving change | Refactor, error text, performance, with all existing tests and fixtures unchanged | `crates/*/src/` | Required checks green; no edit to any existing test or fixture expectation; reviewer states why behavior is unchanged | Code owner |
| D. Semantic or protocol change | Any change to outcomes, aggregation, reason or error codes, report fields, contract format, rule semantics, exit codes, CLI flags, decimal or JSON handling, limits | `crates/meaningproof-core/src/`, `crates/meaningproof-cli/src/main.rs`, existing expectations in tests and `examples/`, `docs/design/MVP_CONTRACT_AND_REPORT.md` | Accepted issue or protocol proposal (open at least 14 days unless it fixes a defect); tests; updated format document, `NAMING_CONVENTIONS.md`, `CHANGELOG.md`, `VERSIONING.md`, README status table; migration note if breaking | Founder only |
| E. Dependency change | Add, remove or update a crate or action, including Dependabot | `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.github/dependabot.yml`, `uses:` lines | Reason recorded in `TECHNOLOGY_STACK.md` (maintenance, advisories, license, transitive tree, alternatives); `Cargo.lock` change matches `Cargo.toml`; security jobs green; actions pinned to full SHA | Founder only |
| F. Automation and security | Workflows, scripts, rulesets as code, release | `.github/`, `scripts/` | Separate pull request; tested on a branch in the founder's repository, not only in the fork; no new secrets or permissions without a written reason | Founder only |
| G. Governance and policy | License, notice, security policy, governance, versioning, release policy, this directory | `LICENSE`, `NOTICE`, `SECURITY.md`, `GOVERNANCE.md`, `CODE_OF_CONDUCT.md`, `VERSIONING.md`, `docs/GOVERNANCE.md`, `docs/RELEASE_POLICY.md`, `docs/governance/`, `docs/security/` | Open at least 14 days for governance changes | Founder only |

An architecture change (new crate, new boundary, language or format change) additionally needs an ADR under `docs/architecture/decisions/` and is Class D regardless of paths.

## Required checks (target)

A pull request into `main` MUST have these green before merge:

- `CI success` (aggregates formatting, clippy, rustdoc, tests on Linux and macOS, minimum supported Rust version, DCO).
- The security jobs (`cargo-audit`, `cargo-deny`) and `Dependency review`.
- `CodeQL`, once its behavior on fork pull requests is verified.

Check names MUST be copied from runs that have executed on GitHub. As of 2026-12-02 no run result was readable, so no name is confirmed. Skipped required checks MUST NOT count as success for pull requests.

## Branch and review rules (target)

The rules map to checklist items and are not enforced until those items are verified:

| Rule | Checklist item |
|---|---|
| Pull request required for `main`; direct push, force push and deletion blocked | 4 |
| One approval; code-owner review required; stale approvals dismissed; conversations resolved; branch up to date | 4 |
| Owner is the only bypass actor, pull-request-only mode, each use logged in an issue | 5 |
| Tag creation restricted to the owner | 6 |
| Workflows from fork pull requests need approval for all external contributors (done 2026-12-02) | 9 |
| Squash merge preferred; head branches deleted after merge | 16 |

Because GitHub does not let an author approve their own pull request, the founder's own pull requests use the bypass path (item 5) and SHOULD still wait for all required checks.

## Branch and commit conventions

Branches in forks SHOULD be named `<type>/<short-subject>` with type one of `fix`, `feat`, `docs`, `test`, `ci`, `deps`. `main` is the only long-lived branch. Commit messages follow [CONTRIBUTING.md](../../CONTRIBUTING.md) and carry a `Signed-off-by` line (Developer Certificate of Origin). The sign-off is a statement by the contributor, not an identity check.

## Reviewer duties

The reviewer of a fork pull request MUST apply the [reviewer checklist](CONTRIBUTION_SECURITY_STANDARD.md#reviewer-checklist) before approving, MUST NOT run unreviewed pull request code outside a disposable environment, and MUST NOT approve a Class D to G change that lacks the evidence in the matrix.

## Exceptions and emergencies

An emergency change to `main` (for example a broken required check) uses the owner bypass, is recorded in an issue within 24 hours, and is followed by a normal pull request correcting any bypassed requirement. This policy is changed only by a Class G pull request.
