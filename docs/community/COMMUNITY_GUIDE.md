# Community guide

This guide describes how participation is organized. It does not describe an existing community; none exists yet.

## Participation areas and boundaries

| Area | You can | You cannot (without the stated process) |
|---|---|---|
| A. Core development | Fix defects, improve errors, add tests, measure performance | Change outcomes, exit codes or report fields without an accepted issue |
| B. Open testing and conformance | Submit and review cases, propose adversarial inputs | Merge cases whose expected results come from the tool's own output |
| C. Semantic protocol research | Write proposals and standards analyses | Change normative rules or formats by pull request alone; proposals need the process in GOVERNANCE.md |
| D. Supply-chain domain research | Describe real mappings and failures, review use-case assumptions | Contribute confidential data or claim GS1 or UCUM conformance |
| E. AI semantic verification research | Write research notes, evaluation designs and critiques | Add an AI component to the verifier; none is planned for the current core |

Duplicate specifications are not accepted. If a document on the same topic exists, extend or correct it.

## Processes

| Request | Route |
|---|---|
| Bug | Bug report issue |
| Feature | Feature request issue, discussed before implementation |
| Rule, contract or report change; research direction | Protocol or research proposal issue; at least 14 days open for comment |
| Test case | Test case submission issue or pull request |
| Question or idea | Discussions, if the maintainer has enabled them |
| Security | Private advisory form in SECURITY.md |

## Labels (proposed)

`bug`, `enhancement`, `protocol`, `test-case`, `core`, `docs`, `research-supply-chain`, `research-ai`, `good first issue`, `help wanted`, `needs-triage`, `blocked`, `wontfix`. A "good first issue" is a small change with a clear expected outcome and no effect on normative behavior; none are published yet.

## Discussion categories (proposed, if enabled)

Q&A, Ideas, Research, Show and tell, Announcements (maintainer only).

## Review

The maintainer reviews pull requests when time allows; there is no response-time commitment. Critical areas (verification logic, protocol definitions, security, CI and release configuration, governance) always need the founder's review via code owners.

## Recognition

Contributors are credited through Git history, release notes and the changelog. The project makes no offer of employment, equity, payment or grants.

## Independent challenge

Contributors are encouraged to challenge technical claims, rules and test expectations. A documented, reproducible disagreement is a valued contribution.
