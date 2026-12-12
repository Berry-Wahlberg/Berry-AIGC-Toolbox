## Trunk-based workflow switch (2026-12-13)

The repository moved from `dev` → `main` to trunk-based development as part of
the v0.7.1 follow-up. This note records the change and its scope.

### What changed

- **`main` is the trunk.** Feature, fix, chore and docs branches start from and
  target `main`; a release is a tag on `main`. Direct pushes stay blocked and a
  PR still requires an approving review; the maintainer account may merge its
  own maintenance and release PRs with `--admin`.
- **`dev` is retired.** Before deletion it was archived as the annotated tag
  `archive/dev-final`, so the branch tip stays reachable.
- **CI filters.** `.github/workflows/ci.yml`, `pages.yml`,
  `signed-update-qualification.yml` and `windows-installer-size.yml` no longer
  listen on `dev`.
- **Documents rewritten for the new model.** `BRANCH_POLICY.md` (policy version
  4.0), `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md`, `docs/RELEASING.md`,
  `docs/DELIVERY_ROADMAP.md`, `docs/ENGINEERING_HANDOFF.md`,
  `docs/HANDOFF_PROMPTS.md`, `docs/OMERA_RENAME_EXECUTION.md`,
  `docs/TASK_ASSIGNMENT_BOARD.md`, `docs/STABILIZATION_EXECUTION.md`,
  `docs/COMFY_STUDIO.md`, `docs/GUI_REFINEMENT.md`,
  `docs/IMAGE_TRANSFORM_PLAN.md` and the four README language editions.
- **Historical receipts keep their wording.** `docs/VALIDATION_STATUS.md`,
  `docs/SIGNED_UPDATES.md` and other dated logs still describe work that
  actually happened on `dev`; they are records, not instructions.

### What did not change

No application code, database schema, configuration field, application identity,
update trust input or release asset format changed. Schema stays at v19.

### Verification

Documentation and workflow-trigger edits only. The checks below ran on the
parent commit; this change alters no compiled source or test.

- `pnpm run build`, `pnpm run test:stack` (390 passed / 2 skipped),
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` — all passed on v0.7.1
- `node scripts/generate-ipc-reference.mjs --check` — 171 signatures
- `node scripts/generate-release-notes.mjs --check` — v0.7.1 in seven languages
