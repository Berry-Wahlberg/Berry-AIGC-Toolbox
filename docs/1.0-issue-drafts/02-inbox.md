# Inbox: one triage queue for unfiled and captured items (M21, ships in 0.8.0)

Labels: `enhancement`, `area:ui`, `area:files`, `priority:p2`

Tracking: M21 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).

## Problem

The 1.0 plan names "One Inbox" as the first of the four connective pieces: web captures, ComfyUI outputs, imported uncategorized items and dropped files all land in the same triage queue. There is no such surface today, and the import work makes its absence concrete — in three sampled Eagle libraries, 18–61% of items belong to no folder at all.

Those items exist in the database after import but have no place in the sidebar: the Folders section only lists registered folders, so an unfiled item is reachable only through "All Images" or a search. A designer importing 572 references would land 348 of them somewhere they cannot triage.

## Proposed outcome

A first-class **Inbox** destination in the sidebar that collects everything not yet filed:

- Items from an Eagle import with an empty `folders[]`.
- Items captured through the extension before a destination is chosen.
- ComfyUI completion outputs that landed without a destination.
- Files dropped or pasted onto the gallery without a destination.

From the Inbox a user can select items and file them into a folder, album or tag with the existing batch actions, or leave them. The count is visible in the sidebar like the folder counts already are.

## Design constraints

- Inbox is a **view over existing records**, not a new folder row and not a new table. Filing an item out of Inbox must not copy files or rewrite paths.
- It must not disturb the performance invariants: the count comes from the same bounded aggregation the sidebar already uses, and the list is paginated with the existing keyset cursors.
- "Unfiled" needs a definition that survives the linked/managed/pipeline folder modes. An item in a pipeline source folder that has not yet been harvested is not unfiled; an item whose folder was removed is.
- No new IPC command unless the existing query grammar cannot express the predicate; if a command is needed, regenerate `docs/IPC_REFERENCE.md`.

## Acceptance criteria

- [ ] After an Eagle import, the Inbox count equals the number of imported items with no folder, and the items are listed.
- [ ] Filing an item from the Inbox into a folder removes it from the Inbox and leaves the file on disk untouched.
- [ ] Drag and drop from the Inbox into a sidebar folder or album works, including multiple selection.
- [ ] The sidebar count updates live through the existing library-change event, without a restart.
- [ ] A library with 100k items renders the Inbox count within the existing sidebar aggregation budget; p95 recorded.
- [ ] Seven locales for every new string.
- [ ] Linked, managed and pipeline folders are unaffected: an item inside any registered folder is not counted as unfiled.

## Scope and dependencies

Depends on the Eagle import (M21) and shares its release. Small independently of import; the work is mostly the query predicate and the sidebar entry. Milestone 19's facet work later reuses the same aggregation path.
