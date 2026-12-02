# Release Policy

## Authorization

No tag, public release, package publication or change of repository visibility occurs without explicit authorization from the repository owner. The repository is currently private.

## Release-readiness checklist

Before any release, each item must be verified and recorded in a release-readiness report:

1. All component versions validated against [VERSIONING.md](VERSIONING.md) and the registry.
2. Schema and API compatibility verified against the previous version.
3. Required tests and validation executed, with results reported as passed, failed, skipped or not executed.
4. Documentation reviewed and consistent with actual implementation status.
5. Each affected component's `CHANGELOG.md` updated.
6. Security review completed and no unresolved critical vulnerabilities.
7. Licensing and dependency licenses reviewed.
8. Release notes written and version identifier confirmed immutable.
