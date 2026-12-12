# Folder-level tags with opt-in inheritance (M21, ships in 0.8.0)

Labels: `enhancement`, `area:storage`, `priority:p3`

Tracking: M21 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).

## Problem

Tags today attach to files only. When a designer organizes by project ("Brand refresh 2026", "Client A"), the project name has to be applied to every file individually, and a file added to the folder later silently misses it. Eagle supports folder-level tags and the 1.0 import maps multi-folder memberships onto them, so this feature is on the import's critical path, not a spare idea.

## Proposed outcome

Tags that can be attached to a folder:

- A folder carries its own tags, visible and editable in the sidebar or the folder's context menu.
- **Opt-in inheritance**: a folder can declare that its tags apply to items beneath it. Inheritance is per folder and off by default.
- Inherited tags are distinguishable from directly applied tags in the Inspector, so a user can tell why an item is tagged.
- Bulk rename, merge and delete for folder tags, with the same confirmation discipline as file tags.

## Design constraints

- **Linked folders stay read-only on disk.** Folder tags live in the database only. No `.tag` files, no sidecars, nothing written into a linked folder.
- Inheritance must apply **exactly once** across a nested path. With `A/B/C` all inheriting, an item in `C` gets each tag once, not three times.
- Changing a folder's tags must not retroactively rewrite anything without confirmation. Removed tags disappear from items through the query layer; they are not deleted from files that had them applied directly.
- Creating a folder tag from an Eagle multi-folder import (§ Multi-folder items in the import issue) must be idempotent: re-running the import must not create `Brand refresh` twice.
- Inherited tags must be filterable through the existing `tag:` token without changing what that token means for directly applied tags.

## Acceptance criteria

- [ ] A folder can be tagged, and the tags are shown in the sidebar and the Inspector.
- [ ] With inheritance on for `A/B/C`, an item in `C` receives each inherited tag exactly once, and the Inspector distinguishes inherited from direct tags.
- [ ] With inheritance off, an item in `C` receives only its direct tags.
- [ ] Filtering by a folder tag returns items that carry it directly and by inheritance, with the count matching what the sidebar shows.
- [ ] Bulk rename, merge and delete update every affected item's effective tags, and a delete that affects inherited items asks before proceeding.
- [ ] No file or directory inside a linked folder is created, modified or touched; verified by fingerprinting the folder before and after.
- [ ] Re-running an Eagle import that creates folder tags produces no duplicates.
- [ ] Seven locales for every new string.

## Scope and dependencies

- Schema v20 adds `folders.inherit_tags` and the `folder_tags` join table.
- Depends on the import for its first real use case, and on the Inbox/Smart Folder sidebar work for placement.
- Estimate: 2.0 engineer-weeks. This is the first item cut if the calendar slips — see the change-control order in the 1.0 plan.
