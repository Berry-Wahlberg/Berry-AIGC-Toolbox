# Eagle `.library` import (M21, ships in 0.8.0)

Labels: `enhancement`, `area:files`, `priority:p1`

Tracking: M21 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).
Format and field mapping: [OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md §6](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md).

## Problem

Omera's switching feature for 1.0 is that a designer who already keeps references in Eagle can bring the whole library across without abandoning the work they have done organizing it. Today the only migration path is the completed `berry.db` → `omera.db` reader, which does not read Eagle's format at all. Without this, the primary persona has no reason to try Omera, and the capture feature has nothing to land next to.

## Proposed outcome

A one-time, read-only import of an Eagle `.library` folder into the managed vault, with a preview, idempotent re-runs, and a source library that is byte-identical afterwards.

## Format (verified against real libraries)

Confirmed against three Eagle 4.0.0 libraries on disk (142, 572 and 36 items), not assumed from documentation.

```
MyLibrary.library/
├── metadata.json          # nested folders tree, smartFolders, tagsGroups, applicationVersion
├── tags.json              # { historyTags, starredTags }
├── saved-filters.json
├── mtime.json
└── images/
    └── <ITEMID>.info/
        ├── metadata.json  # per-item metadata
        ├── <original>.<ext>
        └── <original>_thumbnail.png
```

Item fields observed: `id`, `name`, `ext`, `size`, `width`, `height`, `btime`, `mtime`, `modificationTime`, `lastModified`, `folders[]`, `tags[]`, `url`, `annotation`, `star`, `palettes[]`, `isDeleted`, `deletedTime`, `noThumbnail`, and video-only `duration`, `resolutionWidth`, `resolutionHeight`.

## Field mapping

| Eagle | Omera | Note |
|---|---|---|
| `folders[].children` | folder tree | Omera `folders` is path-based; materialize the tree as nested paths |
| item `folders[]` | `files.folder_id` | Eagle allows many; see the multi-folder decision below |
| `tags[]` | `tags` + `file_tags` | Name strings in the sampled libraries |
| `star` (0–5 or null) | `files.rating` (1–10 or null) | **Scale differs**: map `star × 2`; 0/null → null |
| `annotation` | `files.notes` | New column in v20 |
| `url` | `files.source_url` | New column in v20; present on nearly every web-sourced item |
| `palettes[]` | item metadata, unindexed | Backfill target for M19; do not build a color index here |
| `_thumbnail.png` | regenerated internally | Do not reuse Eagle thumbnails; tier and cache budgets differ |
| `isDeleted` | skipped and reported | Do not import trashed items |
| folder `password` / `passwordTips` | reported as unsupported | Encrypted folders are out of scope |

## Multi-folder items

Eagle permits an item in several folders; `files` has a single `folder_id`. None of the three sampled libraries contained a multi-folder item, but the format allows it.

Proposed mapping, pending the owner's decision: import into the first folder in `folders[]` and apply a folder tag named after each additional folder, so the extra memberships stay searchable through the 1.0 folder-tag feature. Report the remapping per item in the preview. A `file_folders` join table is the alternative and is not in this estimate, because it changes search, sidebar counts and every folder-scoped query.

## Acceptance criteria

- [ ] A 10,000-item synthetic Eagle fixture imports with folder nesting, tags, ratings, notes and source URLs spot-checkable.
- [ ] All three sampled real libraries import without a panic or an unexplained skip.
- [ ] Preview shows per-status counts (imported, skipped, unsupported, duplicate) before anything is written.
- [ ] A second run on the same library adds no duplicate records; the key is the Eagle item id.
- [ ] An interrupted import leaves either the previous or the new state, never a partial one.
- [ ] The source `.library` is byte-identical afterwards and its mtimes are unchanged.
- [ ] Items with no `folders[]` land in Inbox and are visible after import. In the sampled libraries 18–61% of items are unfiled, so this is the majority case, not an edge case.
- [ ] Trashed, encrypted and unsupported items are reported by category, never silently skipped.
- [ ] `star` 0–5 maps to rating 1–10 (×2) and is clamped on write.
- [ ] No writes go to any external linked folder.

## Scope and dependencies

- Schema v20 must land first: `folders.parent_id`, `files.notes`, `files.source_url`. Import writes these at 0.8.0, which is a release before capture adds `files.source_title` and friends.
- Reuses the receipt, rollback and staged-activation machinery in `src-tauri/src/legacy_migration.rs` and `omera_storage::legacy_activation`, but is a separate reader for a separate format.
- Estimate: 5.5 engineer-weeks. Read-only parsing is roughly a third of that; the rest is mapping, preview, idempotency, rollback and the real-library fixtures.
