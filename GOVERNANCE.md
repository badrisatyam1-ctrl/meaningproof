# Governance

MeaningProof is an experimental, early-stage open-source project. This document describes who decides what today and how that can change. It describes a single-maintainer project; no other maintainers, committees or external organizations exist.

## Roles

| Role | Who today | Authority |
|---|---|---|
| Project founder and original author | Sachin Kumar Pal (GitHub: `sachinkpal`) | Final authority on governance, normative behavior and releases. Owns the official repository. |
| Maintainer | None besides the founder | Reviews and merges changes after the required checks pass. Appointed by the founder. |
| Contributor | Anyone who submits an accepted change | Proposes changes through forks and pull requests. No direct write access. |
| Reviewer | Any person who reviews a pull request | Advises; approval only counts from a maintainer or code owner. |
| Release manager | The founder | Creates tags and publishes releases. |

Authorship is recorded by Git history, not by this table. Commits keep their real authors and committers. Contribution attribution uses the Developer Certificate of Origin (see CONTRIBUTING.md).

## Decision rights

| Decision | Who decides | Process |
|---|---|---|
| Documentation, tests, fixtures, tooling | Maintainer | Pull request with passing checks and one approval from a maintainer or code owner. |
| Verification behavior (outcomes, exit codes, reason codes, report fields) | Founder | Accepted issue, then pull request with tests and documentation, then approval from the founder. |
| Normative protocol rules, contract and report formats, schemas, test vectors | Founder, after a public proposal period | Protocol proposal issue (minimum 14 days open for comment unless it fixes a defect), pull request, approval from the founder. |
| Security and release workflows, repository settings, dependencies | Founder | Pull request reviewed by the founder; settings changes are recorded in the pull request or an issue. |
| Releases and tags | Founder | Release workflow plus manual publication; see docs/RELEASE_POLICY.md. |
| Governance changes | Founder | Pull request that stays open for at least 14 days. |
| Appointing or removing maintainers | Founder | Public note in an issue; permissions recorded in the settings checklist. |

When the community grows, the founder intends to move normative decisions to a documented maintainer group. That is a future intention, not a current structure.

## Protocol governance

The normative specification, schemas and test vectors, once they exist, must be independent of any one implementation. The Rust implementation is the reference implementation, not the definition of the protocol. If the implementation and the specification disagree, the disagreement is recorded as an issue and resolved by an explicit change to one of them; the specification is not edited silently to match the code. No normative specification has been published yet; the current format descriptions in `docs/design/` are drafts.

## Repository permissions

External contributors work through forks. Nobody receives write or admin access by default. Triage access may be granted to regular reviewers; write access only to appointed maintainers. The founder holds admin access and keeps a documented emergency path (repository admin bypass, used only for recovery and logged in an issue afterwards).

Branch protection, code-owner review, required checks and tag restrictions are GitHub settings. Files in this repository do not enforce them; see [docs/governance/GITHUB_SETTINGS_CHECKLIST.md](docs/governance/GITHUB_SETTINGS_CHECKLIST.md) for the intended configuration and how to verify it.

## Name and marks

"MeaningProof" is the project's working name. No trademark registration is claimed. Until a policy is adopted, do not present a fork or a product as the official MeaningProof project, and do not claim that an implementation is "certified" or "conformant". A conformance suite and any certification process do not exist yet.

## Conduct and disputes

All participation follows [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Technical disagreements are settled in the relevant issue or pull request by argument and evidence; if consensus is not reached, the founder decides and records the reason. Conduct reports go to the contact in the code of conduct.

## Repository-level rules

Authorship, local tooling, versioning and release authorization rules are in [docs/GOVERNANCE.md](docs/GOVERNANCE.md). Versioning is in [VERSIONING.md](VERSIONING.md).
