# Clipboard and drag ingest with destination picker and hash dedupe (M21, ships in 0.8.0)

Labels: `enhancement`, `area:files`, `area:ui`, `priority:p3`

Tracking: M21 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).

## Problem

Getting an image into Omera from outside requires a file dialog today. A designer copying a reference from a browser, or dragging a folder of renders in, hits a modal-first workflow that is slower than the rest of the app.

## Proposed outcome

- **Paste**: with the gallery focused and no text input active, pasting an image writes it into the library; pasting a file list imports those files.
- **Drop**: dropping files onto the gallery imports them, with a destination picker that offers a remembered default and a folder/album/tag choice.
- Both paths land in **Inbox** when no destination is chosen.
- **Duplicate detection**: importing a file whose content hash already exists in the library offers to add the existing item to the destination instead of storing a second copy.

## Design constraints

- **Clipboard paste must not hijack text fields.** When focus is in the search bar, a rename field, the prompt editor or any textarea, paste behaves normally. Cover this explicitly; it is the most common regression in "paste anywhere" features.
- Dedupe needs a **stored** content hash. Today a hash is computed per pipeline harvest in `crates/omera-scan/src/pipeline.rs` and never kept on `files`, so schema v20 must add `files.content_hash` (nullable, indexed). Hashing is computed on ingest and backfilled lazily; it is not a startup scan.
- Paste and drop must be cancellable, and a cancelled operation must leave **no partial records and no orphaned files**. Stage the file, commit the record, then move into place, in that order.
- Destination picker must be keyboard operable and reachable without a mouse.
- 50-file drops are the tested upper bound in the acceptance criteria; a larger drop should queue rather than block the UI.

## Acceptance criteria

- [ ] Pasting an image with the gallery focused writes it to the library and shows it without a restart.
- [ ] Pasting into the search bar, a textarea or the prompt editor pastes text and does not create a file.
- [ ] A 1-file drop and a 50-file drop both import correctly, with progress and a per-file outcome.
- [ ] Cancelling a drop or paste mid-way leaves no partial database records and no files behind in the vault.
- [ ] Dropping a file whose hash already exists prompts to reuse the existing item instead of creating a duplicate; choosing "add another copy" still works.
- [ ] The destination picker is fully keyboard operable.
- [ ] Items with no chosen destination appear in Inbox.
- [ ] No writes to external linked folders.
- [ ] Seven locales for every new string.

## Scope and dependencies

- Schema v20 adds `files.content_hash`.
- The Inbox issue is a dependency for the "no destination" path; clipboard can ship without Smart Folders but not without Inbox.
- Estimate: 1.0 engineer-week.
