# Branch Management Policy

## Overview

The repository is **trunk-based**. `main` is the single long-lived development
and release branch: every feature, fix, chore and documentation PR targets
`main`, and releases are tagged from `main`.

> **All pull requests target `main`. Releases are tags on `main`. There is no
> `dev` integration branch.**

## Branch Structure

### `main` — Trunk (default, protected)

- 🔒 **Protected branch** — direct pushes are **FORBIDDEN**; every change lands
  through a pull request
- Accepts feature, fix, chore and documentation PRs from short-lived branches
- Force pushes and deletions are blocked
- Conversation resolution required
- Requires one approving review. The maintainer account may merge with
  `--admin` for its own release and maintenance PRs; that bypass is a deliberate
  owner decision, not a route for contributors
- Tags `vX.Y.Z` mark releases; a tag push dispatches the signed release workflow

### Short-Lived Branches

- **Naming**: `feature/<name>`, `fix/<name>`, `chore/<name>`, `docs/<name>`
  - Example: `feature/metadata-parser`
  - Example: `fix/stacking-ux-performance`
  - Example: `docs/branch-policy-update`
- **Workflow**:
  1. Create from `main`: `git checkout main && git pull && git checkout -b feature/your-feature`
  2. Make commits with clear messages
  3. Push and open a PR **targeting `main`**
  4. After merge, the branch is deleted

Branches are expected to be short-lived: land the change, then delete the
branch. Long-running integration branches re-create the `dev` bottleneck this
policy removed.

### `dev` — Removed

`dev` was the integration branch until v0.7.1. It is archived as the tag
`archive/dev-final` and deleted. Historical documents and receipts that mention
`dev` describe that period; they are not instructions for current work.

### `old/main` — Legacy Archive (read-only)

- Archive of the legacy C#/.NET codebase (WPF v1.x + Avalonia v2.0), full history preserved
- Reference only; no development happens here

## Release Process

1. Development happens in short-lived branches whose PRs target `main`
2. Increment the version number across the project on a `chore/release-<version>` branch
3. Merge that preparation PR into `main`
4. Tag the merged `main` commit (`vX.Y.Z`) and push the tag to trigger GitHub
   Actions release publishing
5. `main` always reflects the latest official release

## Branch Protection Rules

### `main`

✅ **Enabled Rules**:
- Require pull request reviews before merging
- Dismiss stale reviews when new commits are pushed
- Require conversation resolution before merging
- Block force pushes
- Block deletions

❌ **Direct pushes to `main` are BLOCKED**

Linear history is **not** required: release preparation and maintenance merges
use merge commits so each signed publication keeps its small, attributable
commits.

## Workflow Example

```bash
# Start a feature branch from main
git checkout main
git pull origin main
git checkout -b feature/my-feature

# Make changes and commit
git add .
git commit -m "feat: add new feature"

# Push and create a PR targeting main
git push -u origin feature/my-feature
gh pr create --base main --title "feat: my feature"

# After merge, sync local main and delete the branch
git checkout main
git pull origin main
git branch -d feature/my-feature

# Release: bump on a chore branch, merge, then tag the merged main commit
git tag -a v0.8.0 -m "Omera v0.8.0"
git push origin v0.8.0
```

## Questions?

If you have questions about this policy, please open an issue or reach out to the maintainers.

---

**Last Updated**: 2026-12-13
**Policy Version**: 4.0
