# CI/CD and pull request forensic audit

Status: audit report. Audited commit `27e2640` on `main`, 2026-12-02. Findings describe the state at that time. Recommendations are proposals (Designed); none is implemented. Companion documents: [PR governance policy](PR_GOVERNANCE_POLICY.md), [contribution security standard](CONTRIBUTION_SECURITY_STANDARD.md), [release security policy](RELEASE_SECURITY_POLICY.md). Settings are tracked in [the GitHub settings checklist](../governance/GITHUB_SETTINGS_CHECKLIST.md), which stays the single source for settings and their verification status.

Evidence labels: **[RAN]** a command executed during this audit; **[API]** read from the GitHub API during this audit; **[FILE]** read from a file in the repository; **[NV]** not verified.

## 1. Verdict

The repository is not ready to accept external pull requests as a controlled process, and not ready to publish official releases. Nothing found is an active compromise. The gaps are missing enforcement: the files describe a controlled process that GitHub is not yet configured to enforce.

### Already secure

- Workflow token is read-only by default, at file level in every workflow [FILE] and at repository level [API]. Actions cannot approve pull requests [API].
- No `pull_request_target`, `workflow_run` or comment-triggered workflow exists [FILE]. Triggers are `pull_request`, `push` to `main`, version tags, schedules and one `workflow_dispatch` [FILE].
- All 7 distinct third-party action references are pinned to full commit SHAs, and each SHA exists in its repository [API]. Whether each SHA matches the version named in its comment is [NV].
- All checkouts set `persist-credentials: false` [FILE]. No `${{ }}` expression appears inside a `run:` script; values pass through `env:` [FILE, grep].
- The repository has 0 secrets, 0 variables and 0 environments [API]. A fork pull request therefore has nothing to steal.
- Approval is required before workflows run for every external contributor [API].
- Secret scanning, push protection, Dependabot security updates and private vulnerability reporting are enabled [API].
- One collaborator exists (the founder); no external write access [API].
- Rust: `cargo fmt --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo build --locked --workspace --all-targets --all-features`, `cargo doc` with warnings denied, and `cargo test --locked --workspace --all-features` all exited 0; 56 tests passed, 0 failed [RAN]. The lockfile is in sync (`cargo metadata --locked`) [RAN].
- `unsafe_code = "forbid"`; `unwrap`, `expect` and `panic` are denied by lint; none appear in non-test source [FILE, grep]. Three direct dependencies in the core crate [RAN].

### Missing

- No branch protection and no ruleset on `main`; the branch reports `protected: false` [API]. No tag ruleset; no tags exist [API].
- No required status checks, no required reviews, no code-owner enforcement. A direct push, force push or deletion of `main` by the owner is technically possible [API: no protection].
- No `release` environment exists [API].
- No workflow run result could be read: the runs API returned 0 runs during this audit [API]. The founder reported one passing and one failing run in the web interface; those are [NV]. No green CI result is established.
- `cargo-audit`, `cargo-deny` and `actionlint` are not installed and were not run [RAN: not installed]. Free disk space was 2.4 GiB, so they were not installed.
- Code scanning has no analysis; default setup is `not-configured` [API].
- No SBOM, no signed-tag verification, no pinned toolchain for release builds.
- No test pins the exact report bytes or the format version constants (section 5).

### Incorrectly or weakly configured

- `release.yml` references `environment: release`, which does not exist. GitHub creates a missing environment without reviewers on first use, so the intended approval pause would not occur.
- The `CI success` aggregator treats `skipped` as success for every job, including on pull requests.
- The DCO check runs `scripts/check-dco.sh` from the pull request's own contents, so a pull request can change the check that judges it.
- Allowed actions are "all" and SHA pinning is not enforced [API].
- Merge commits are allowed; head branches are not deleted on merge [API].

### Must be fixed before accepting external pull requests

R-01, R-02, R-03 in the risk register (section 9): enforce a ruleset with required checks and code-owner review, obtain one verified green run on `main` first so the required check names are real, and keep workflow, script, policy and dependency files behind code-owner review.

### Must be fixed before publishing official releases

R-04 to R-09: the `release` environment with reviewers, a tag ruleset, a pinned toolchain and SBOM decision, executed advisory and license scans, a working code-scanning configuration, and a golden report and format-version test.

## 2. Method and limits

Read every workflow, `dependabot.yml`, `deny.toml`, `CODEOWNERS` and `scripts/check-dco.sh`. Read repository settings through the GitHub API as the repository owner. Ran the Rust commands locally on macOS x86_64 with the stable toolchain. Queried the OSV vulnerability database for all 77 external crates in `Cargo.lock`: 77 queried, 0 with advisories [RAN, 2026-12-02]. This is not `cargo audit`; it uses a different tool and database aggregation. An approximate license check over `cargo metadata` found no license outside the `deny.toml` allowlist [RAN]; this is not `cargo deny`.

Not inspectable with the available token: webhooks (missing scope `admin:repo_hook`), billing, two-factor status, the web interface's Actions history. Not run: any workflow on GitHub (no result readable), the Linux build, the minimum-supported-Rust job, coverage measurement, fuzzing. No coverage figure is claimed.

## 3. Workflow inventory [FILE]

| Workflow | Triggers | Token permissions | Secrets used | Third-party actions |
|---|---|---|---|---|
| `ci.yml` | `pull_request` (any branch), `push` to `main` | `contents: read` | none | `actions/checkout` |
| `security.yml` | `pull_request`, `push` to `main`, weekly schedule, `workflow_dispatch` | `contents: read` | none | `actions/checkout`, `actions/dependency-review-action` |
| `codeql.yml` | `pull_request` to `main`, `push` to `main`, weekly schedule | `contents: read`; job adds `security-events: write` | none | `actions/checkout`, `github/codeql-action/init`, `.../analyze` |
| `release.yml` | `push` of tags `v[0-9]+.[0-9]+.[0-9]+*` | `contents: read`; publish job adds `contents: write`, `id-token: write`, `attestations: write` | `github.token` only | checkout, upload and download artifact, `actions/attest-build-provenance` |

Observations:

- `pull_request` from a fork receives a read-only token and no secrets regardless of the file's permissions. Write permissions in `codeql.yml` and `release.yml` are job-level and necessary for their purpose.
- Code from a pull request runs on GitHub-hosted runners (`cargo build`, `cargo test`, build scripts, procedural macros). The blast radius is an ephemeral runner with a read-only token and no secrets. Self-hosted runners MUST NOT be attached to this public repository.
- A pull request runs the workflow files from its own merge commit. A pull request can therefore modify `ci.yml`, `security.yml`, `deny.toml` or `scripts/check-dco.sh` to weaken its own checks. Required status check names alone do not prevent this; code-owner review of those paths does. This is risk R-03.
- `release.yml` can only be triggered by someone able to push a tag. Today that is the owner alone because no one else has write access; no tag ruleset enforces it.

## 4. Governance findings [API unless stated]

| Control | State | Inspectable? |
|---|---|---|
| Branch protection on `main` | None (404 "Branch not protected") | Yes |
| Rulesets | `[]` | Yes |
| Direct push, force push, deletion of `main` | Not restricted | Yes |
| Required pull request reviews, code-owner review, stale approval dismissal, conversation resolution | Not configured | Yes |
| Required status checks | None | Yes |
| Administrative bypass | Not applicable until a ruleset exists; the owner is admin | Yes |
| Tag and release protection | None; 0 tags | Yes |
| Environments | None | Yes |
| Allowed actions / SHA pinning requirement | all / not required | Yes |
| Fork pull request approval | All external contributors | Yes |
| Merge methods | merge, squash and rebase all allowed; auto-merge off; branch auto-delete off | Yes |
| Collaborators | 1 (owner, admin) | Yes |
| Commit signature of `main` head | `27e2640` reported `verified: true, reason: valid` by GitHub | Yes |
| Two-factor authentication, recovery codes, signing key backup | Unknown | Manual only |
| Billing and Actions minutes | Founder reports resolved | Manual only |

`CODEOWNERS` assigns every path to the founder (`*` and explicit entries) [FILE]. It requests review automatically; it becomes mandatory only when a ruleset requires code-owner review. With a single owner, GitHub does not let an author approve their own pull request, so the founder's own pull requests cannot satisfy a required approval without a bypass entry. The checklist (item 5) already records this.

## 5. Rust quality and semantic integrity

### Commands [RAN 2026-12-02]

| Check | Result | Notes |
|---|---|---|
| `cargo fmt --all --check` | Passed | |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Passed | The workspace declares no features, so `--all-features` equals the default. CI omits `--all-features`; equivalent today. |
| `cargo build --locked --workspace --all-targets --all-features` | Passed | |
| `cargo doc --locked --workspace --no-deps --all-features` with `RUSTDOCFLAGS=-D warnings` | Passed | |
| `cargo test --locked --workspace --all-features` | Passed | 56 passed, 0 failed, 0 ignored |
| `cargo metadata --locked` | Passed | Lockfile in sync |
| OSV query, 77 crates | 0 advisories | Not `cargo audit` |
| License allowlist approximation | 0 violations | Not `cargo deny` |
| `cargo audit`, `cargo deny`, `actionlint` | Not executed | Tools not installed |
| Coverage, fuzzing, mutation testing | Not executed | No tool installed; no figure claimed |
| Linux build, MSRV 1.88 job | Not executed in this audit | MSRV was run on an earlier date; see the design note |

### Does a pull request check protect the semantics?

| Property | Protecting tests [FILE] | Gap |
|---|---|---|
| Deterministic verification | `redaction::both_disclosure_modes_are_deterministic`, `properties::verification_is_deterministic`, finance `reports_are_byte_for_byte_deterministic` | Determinism is tested by comparing two runs; no test pins expected report bytes |
| Exact decimal semantics | `semantics` (28-digit limit, literal grammar, rounding, minor units, overflow), `properties` | None identified |
| Identity preservation | `supply_chain::identity_boundaries`, `different_identifiers_never_pass`, fixtures | Absent, null and optional handling is tested only through the monetary rule; no identity-specific test |
| Quantity and measurement | `supply_chain::quantity_and_precision_boundaries`, `exact_kg_to_g_conversion_...`, `semantics::quantity_overflow_is_an_error` | No test asserts `SIGN_CHANGE` for a quantity rule |
| Aggregation precedence | `aggregation` suite: every sequence of up to four outcomes against an independent oracle | None identified |
| Explicit outcomes and exit codes | `aggregation::exit_codes_are_unchanged`, 5 CLI tests | None identified |
| Reason-code consistency | Every code except `NULL_NOT_ALLOWED` and `OK` is asserted by at least one test [RAN grep] | `NULL_NOT_ALLOWED` is emitted (`evaluate/presence.rs`) and never asserted; no automated check that documented codes equal code enum (a one-off script found 14 reason and 8 error codes all present in `NAMING_CONVENTIONS.md`) |
| Fail-safe unsupported semantics | `supply_chain` and `finance_examples` unsupported-rule tests; `aggregation::an_unevaluable_rule_never_hides_a_confirmed_failure` | None identified |
| Backward compatibility | None | Only format version 0.1.0 exists. No test asserts `CONTRACT_VERSION`, `REPORT_VERSION` or `REPORT_FORMAT`, so a silent change would pass CI |
| Regression fixtures | `supply_chain::every_fixture_is_covered_by_a_test` | No such check for `examples/finance/` |
| Documentation-to-code consistency | None automated | Reason codes are listed in `NAMING_CONVENTIONS.md`, not in `MVP_CONTRACT_AND_REPORT.md`; two documents must otherwise be kept aligned by review |

Expected results in the tests were written by the same author as the rules and the engine; no independent review has occurred. A green CI run therefore shows consistency with the author's expectations, not correctness.

### Changes that MUST require Code Owner approval

Any change to: `crates/meaningproof-core/src/` (every file); `crates/meaningproof-cli/src/main.rs` (exit codes, flags); `crates/**/tests/` and `examples/` (expected results); `docs/design/MVP_CONTRACT_AND_REPORT.md`; `Cargo.toml`, `Cargo.lock`, `deny.toml`; `.github/`; `scripts/`; `LICENSE`, `NOTICE`, `SECURITY.md`, `GOVERNANCE.md`, `VERSIONING.md`, `docs/GOVERNANCE.md`, `docs/RELEASE_POLICY.md`, `docs/governance/`, `docs/security/`; and any new `.cargo/`, `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `build.rs`. Today `CODEOWNERS` already assigns all of these to the founder through `*`. The approval matrix is in the [PR governance policy](PR_GOVERNANCE_POLICY.md).

## 6. Architecture and structure check

Compared with `docs/architecture/` and `docs/design/ARCHITECTURE_OVERVIEW.md` [FILE, RAN]:

- Two crates exist, `meaningproof-core` and `meaningproof-cli`; both are registered in `VERSIONING.md`. No unauthorized crate. The core depends only on `serde`, `serde_json`, `rust_decimal`; the CLI depends only on the core.
- No duplicate sources of truth identified beyond the one noted above (reason codes documented in one place, not in the format specification).
- `getrandom` (three versions) appears only in the dev-dependency chain through `proptest`; `cargo tree --edges normal` for each version prints nothing on the host target (x86_64 macOS). Other targets were not checked [RAN]. The verification code itself uses no randomness, clock or I/O (see `lib.rs` and ADR-0001).
- No naming violation was found in Rust identifiers by `clippy`; documents follow `NAMING_CONVENTIONS.md`. File and directory naming has no automated check.
- No unapproved protocol change: the contract and report formats are unchanged since the format registration in `VERSIONING.md`.

## 7. Recommended CI design (Designed, not implemented)

Keep the current four workflows and their trigger model. Changes, in order of value:

1. **One aggregate required check.** Require only `CI success` (the existing aggregator) plus `Security` jobs and `CodeQL` once each has a verified green run. Do not use path filters on required checks, because a required check that is skipped blocks the merge.
2. **Event-aware aggregator.** On `pull_request`, `dco` must be `success`; on `push`, `dco` may be `skipped`. Today `skipped` passes everywhere.
3. **Trusted DCO script.** Run the base branch's copy of `scripts/check-dco.sh`, not the pull request's copy: check out the base SHA into a separate directory and execute that script against the pull request's range.
4. **Documentation consistency job** in `ci.yml`: Markdown relative-link check and a check that every `ReasonCode` and `ErrorCode` in the Rust enums appears in `docs/architecture/NAMING_CONVENTIONS.md`. A small script under `scripts/`, reviewed by the owner. No new dependency.
5. **Golden report and format-version test** in `crates/meaningproof-core/tests/` (a test, not application code) that pins `CONTRACT_FORMAT`, `CONTRACT_VERSION`, `REPORT_FORMAT`, `REPORT_VERSION` and the exact JSON of one report per outcome. Expected bytes written from the specification, reviewed by the owner.
6. **`workflow_dispatch`** on `ci.yml` and `codeql.yml` so runs can be started without a commit.
7. **Pinned toolchain for release builds** (decision: `rust-toolchain.toml` or an explicit version in `release.yml`), so a release build does not change with the `stable` channel.
8. **SBOM and provenance in `release.yml`** after the environment and tag ruleset exist (see the release policy).
9. **CodeQL:** either keep the advanced workflow and keep default setup off, or switch to default setup and delete the file; do not run both. Confirm the behavior of the pull request job for forks before making it required.
10. **Repository settings:** `allowed_actions` set to selected (GitHub-owned and the named actions) and SHA pinning required, after confirming the current pins satisfy it.

Not recommended: `pull_request_target`, self-hosted runners, secrets in pull request workflows, auto-merge, third-party merge bots.

## 8. Current versus recommended posture

| Area | Current | Recommended |
|---|---|---|
| `main` changes | Owner can push, force push, delete | Pull request only; no force push or deletion; owner bypass limited to recovery and logged |
| Required checks | None | `CI success`, security jobs, CodeQL (after verified runs) |
| Review | None enforced | Code-owner review on every pull request |
| Workflow edits by pull requests | Run with the pull request's own version | Same, plus mandatory code-owner review of `.github/`, `scripts/`, `deny.toml` |
| DCO check | Script from pull request code | Script from base branch |
| Tags and releases | No protection | Tag ruleset, `release` environment with the owner as reviewer |
| Actions allow-list | All | Selected, SHA pinning required |
| Scans | Defined, not verified | Verified green on `main`, then required |
| SBOM | None | Generated and attached to each release |
| Semantic regression guard | 56 tests, no format pin | Plus golden report and version test |

## 9. Risk register

Priorities: **P0** must be fixed before any external pull request is accepted; **P1** must be fixed before an official release; **P2** should be fixed soon; **P3** minor.

| ID | Pri | Risk | Evidence | Plan step |
|---|---|---|---|---|
| R-01 | P0 | `main` is unprotected; reviews and checks cannot be enforced | API: no protection, no ruleset | S-02 |
| R-02 | P0 | No verified green CI run; required check names would be guesses | API: 0 runs readable; founder-reported results [NV] | S-01 |
| R-03 | P0 | A pull request can edit workflows, `deny.toml` or the DCO script to weaken its own checks | `pull_request` runs the PR's merge commit [FILE] | S-02, S-05 |
| R-04 | P1 | `release` environment missing; approval gate would not exist | API: 0 environments | S-07 |
| R-05 | P1 | No tag ruleset; release authority rests on the absence of other collaborators | API: no ruleset | S-07 |
| R-06 | P1 | Release builds use floating `stable`; no SBOM; no reproducibility claim possible | [FILE] | S-08 |
| R-07 | P1 | `cargo-audit`, `cargo-deny`, `actionlint` never executed | [RAN: not installed] | S-01 |
| R-08 | P1 | Code scanning unverified; default setup not configured | API | S-06 |
| R-09 | P1 | No pin of report bytes or format version; `NULL_NOT_ALLOWED` untested | [RAN grep] | S-04 |
| R-10 | P2 | `CI success` treats `skipped` as success on pull requests | [FILE] | S-03 |
| R-11 | P2 | DCO script judged by its own pull request | [FILE] | S-05 |
| R-12 | P2 | Allowed actions "all"; pinning not enforced | API | S-09 |
| R-13 | P2 | One maintainer: self-approval impossible, no continuity | API: 1 collaborator | S-02, governance decision |
| R-14 | P2 | CodeQL job requests `security-events: write` on fork pull requests; behavior unverified | [FILE], [NV] | S-06 |
| R-15 | P2 | Identity presence and quantity sign handling untested directly; no coverage or fuzzing | [FILE] | S-04 |
| R-16 | P2 | Documentation-to-code consistency is manual | [RAN script, one-off] | S-04 |
| R-17 | P3 | Merge commits allowed; branches not auto-deleted | API | S-02 |
| R-18 | P3 | `cargo install` of audit tools compiles from source each run | [FILE] | S-03 |
| R-19 | P3 | CI clippy omits `--all-features` (no features exist today) | [FILE] | S-03 |
| R-20 | P3 | Tag glob `v1.2.3*` also matches `v1.2.3abc` | [FILE] | S-07 |
| R-21 | P3 | Runner labels `*-latest` change over time | [FILE] | S-03 |

## 10. Implementation plan (requires founder approval; nothing below is done)

| Step | Action | Exact paths or location | Acceptance criteria |
|---|---|---|---|
| S-01 | Obtain a baseline: confirm runs start, record every job result, run `cargo audit`, `cargo deny`, `actionlint` where installable | GitHub Actions tab; local tools | A run for CI, Security and CodeQL on `main` has a recorded conclusion; each failure has a recorded cause; unrun tools stay listed as not executed |
| S-02 | Create the `main` ruleset | GitHub Settings > Rules; checklist items 4, 5, 16 | Direct push by a non-bypass actor is rejected; force push and deletion blocked; pull request, one approval and code-owner review required; required checks are the names observed in S-01; stale approvals dismissed; conversations resolved; only the owner in the bypass list, pull-request-only mode |
| S-03 | Fix workflow weaknesses | `.github/workflows/ci.yml`, `security.yml`, `codeql.yml` | `CI success` fails when `dco` is skipped on a pull request; `workflow_dispatch` present; a deliberately failing branch makes the aggregate red |
| S-04 | Add semantic guards | `crates/meaningproof-core/tests/report_format.rs` (new), `scripts/check-docs.sh` (new), CI step in `ci.yml` | Changing a format constant or a reason-code spelling fails a test; adding a reason code without documenting it fails the docs check; `NULL_NOT_ALLOWED` is asserted |
| S-05 | Trusted DCO script | `.github/workflows/ci.yml` (`dco` job) | A pull request that edits `scripts/check-dco.sh` is still judged by the base branch's version |
| S-06 | Decide CodeQL mode and verify fork behavior | `.github/workflows/codeql.yml` or repository default setup | One analysis visible in Security > Code scanning; a test pull request from a fork does not fail for permission reasons |
| S-07 | Release controls | Settings > Environments (`release`), Settings > Rules (tag ruleset); `.github/workflows/release.yml` tag filter | Environment lists the owner as the only reviewer; non-owner tag push is rejected; a pre-release dry run pauses at the environment |
| S-08 | Release reproducibility and SBOM | `rust-toolchain.toml` or `release.yml`; SBOM step in `release.yml` | Toolchain version recorded in the release; SBOM attached; checksums and attestation verify as described in the release policy |
| S-09 | Actions allow-list | Settings > Actions > General (checklist item 7) | Only named actions run; an unpinned action in a test branch is rejected |
| S-10 | Update documents | `docs/governance/GITHUB_SETTINGS_CHECKLIST.md`, `docs/architecture/SOURCE_OF_TRUTH_MAP.md`, `CHANGELOG.md` | Each completed step is recorded with the verification command and date; no setting is described as enabled without verification |

Founder decisions needed: whether to appoint a second maintainer or accept the single-maintainer risk (R-13); the toolchain pinning approach (S-08); CodeQL mode (S-06).
