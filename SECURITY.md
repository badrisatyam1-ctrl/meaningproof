# Security Policy

MeaningProof is an experimental public alpha. It is not production-ready and has had no independent security review.

## Reporting a vulnerability

Report privately through GitHub's [private vulnerability reporting](https://github.com/sachinkpal/meaningproof/security/advisories/new). Do not open a public issue or discussion for security problems. Include the affected commit, a description, and a minimal reproduction using synthetic data.

The maintainer works on a best-effort basis and aims to acknowledge reports within 7 days. No response or fix times are guaranteed. Please allow reasonable time before public disclosure; coordinated disclosure timelines are agreed per report.

## What is in scope

- Inputs that crash, hang or exhaust memory or CPU in the verifier or CLI.
- A wrong PASS: a violated contract rule reported as PASS, or a missing or unsupported check reported as PASS.
- Disclosure of source or target values in a report produced with the default (redacted) settings.
- Weaknesses in repository automation (workflows, release process) that could allow unauthorized changes or releases.

Not in scope: the absence of features listed as unsupported in the documentation; results that depend on an incorrect or incomplete contract; the factual truth of the inputs.

## Supported versions

No version is released. Only the current `main` branch receives fixes. A supported-versions table will be added with the first release.

## What the project does not claim

The project makes no claim of formal verification, cryptographic assurance or compliance with any standard. Security tooling in CI (formatting, lints, tests, dependency advisories, CodeQL) reduces risk and does not establish security.

## Secrets and data

Never include real customer data, personal data, credentials or keys in issues, pull requests or test cases. If you accidentally publish a secret, rotate it first and then tell the maintainer.
