# Contributing

The project is at an early stage and the contribution process will be refined as the protocol specification takes shape.

## Guidelines

- Open an issue before starting substantial work so scope and design can be discussed.
- Keep changes focused and reviewable. Do not add duplicate files or competing sources of truth for a schema, specification or registry.
- Protocol behaviour changes require an update to the specification and test vectors.
- Documentation must reflect actual implementation status. Do not describe planned features as implemented.
- Do not commit secrets, private keys or personal data.
- By contributing, you agree that your contributions are licensed under the Apache License 2.0.

Please follow the [security policy](SECURITY.md) for vulnerability reports rather than opening a public issue.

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
