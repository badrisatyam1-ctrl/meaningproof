# Repository Governance

These rules apply to every repository, package, specification, document and release in the MeaningProof ecosystem.

## Authorship and attribution

- Commits are authored and committed by the responsible human contributor. No tool or service identity appears as author, committer or co-author.
- Project files, comments and metadata carry no tool-generated attribution.
- Commit messages follow the policy in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Local tooling files

Local tool configuration and instruction files are not part of this repository. They are excluded in `.gitignore` and must not be committed. Contributors keep their own local configuration outside version control.

## Versioning

Versioning follows [VERSIONING.md](../VERSIONING.md). The platform version `0.1.0` is an unreleased baseline. Each new independent component is registered with its own version starting at `0.1.0`.

## Release and visibility control

The following require explicit authorization from the repository owner:

- Creating tags or releases.
- Publishing packages, specifications or other artefacts.
- Changing repository visibility. Current state: public since 2026-12-02, made public with the owner's explicit authorization. This is the only document that states the visibility; others link here. Any further change needs new authorization.
- Any other external publication.

The release checklist is in [RELEASE_POLICY.md](RELEASE_POLICY.md).
