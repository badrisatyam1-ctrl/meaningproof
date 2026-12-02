# GitHub settings checklist

Files in the repository do not enable these controls. Each item is a manual setting for the repository owner. Record the date and the person who verified each item in an issue or pull request. Status of every item below at the time of writing: **not verified as enabled**.

Plan dependency: as of 2026-12-02 the repository is private on a personal account and GitHub reports that rulesets require GitHub Pro or a public repository. Branch protection and rulesets therefore cannot be enforced while the repository is private on the free plan. Configure them immediately after the visibility change (or before it, on a paid plan).

| # | Setting | Recommended value | Why | Verify |
|---|---|---|---|---|
| 1 | Account security (owner) | Two-factor authentication with a passkey or hardware key; recovery codes stored offline; verified primary email | Account takeover defeats every other control | Settings > Password and authentication |
| 2 | Commit signing | Upload the signing key (GPG or SSH); keep signing on locally | Shows commits as Verified; does not prove legal identity | A commit page shows "Verified" |
| 3 | Visibility | Public only after explicit owner approval and the pre-publication checklist | Publication is hard to reverse | Settings > General |
| 4 | Ruleset for `main` | Require pull request; 1 approval; require code-owner review; dismiss stale approvals; require conversation resolution; require status check `CI success` and `DCO`; block force pushes and deletion; require branch up to date | Keeps `main` reviewable and unchanged by direct pushes | Settings > Rules; try a direct push from a non-admin account |
| 5 | Solo-maintainer bypass | Add the owner as the only bypass actor, "pull request only" mode; use only for recovery and log each use | With one maintainer a required approval cannot be given on the owner's own pull requests | Ruleset bypass list shows one actor |
| 6 | Tag ruleset | Restrict creation of `v*` tags to the owner; block deletion and updates | Prevents unauthorized releases | Settings > Rules |
| 7 | Actions permissions | Allow GitHub-owned and verified-creator actions only; require actions pinned to full SHA if the option is available | Limits supply-chain exposure | Settings > Actions > General |
| 8 | Workflow token | Default `GITHUB_TOKEN` permissions: read-only; disable "allow Actions to create and approve pull requests" | Least privilege | Settings > Actions > General |
| 9 | Fork pull requests | Require approval for first-time contributors (or all outside collaborators) before workflows run | Stops abuse of CI by drive-by pull requests | Settings > Actions > General |
| 10 | Environment `release` | Create before the first tag; required reviewers = owner; deployment branches and tags restricted to `v*` | The release workflow references it; an environment created implicitly has no protection | Settings > Environments |
| 11 | Private vulnerability reporting | Enable | Required by SECURITY.md | Security tab shows the report form |
| 12 | Secret scanning and push protection | Enable (free for public repositories) | Blocks credential commits | Settings > Code security |
| 13 | Dependency graph, Dependabot alerts and updates | Enable; `dependabot.yml` is already in the repository | Advisory visibility; dependency review needs the graph | Settings > Code security |
| 14 | Code scanning | Enable CodeQL default setup or keep the workflow; not both | Avoid duplicate scans | Security > Code scanning |
| 15 | Issues and Discussions | Enable Issues; enable Discussions only when someone will answer them | Matches issue template links | Settings > General |
| 16 | Merge options | Squash or rebase merge; disallow merge commits if linear history is wanted; delete head branches on merge | Readable history | Settings > General |
| 17 | Release attestations | Public repository (or a plan that supports them) | The release workflow's provenance step needs it | Release shows attestation; `gh attestation verify <file> --repo sachinkpal/meaningproof` |
| 18 | Protected release reviewers | Owner only | No contributor can publish | Environment settings |

CODEOWNERS (`.github/CODEOWNERS`) requests review automatically; it becomes mandatory only with item 4.

## Emergency path

The owner keeps repository admin access and the bypass in item 5 for recovery (for example a broken required check). Every use is recorded in an issue. Admin credentials, signing keys and recovery codes never go into the repository.
