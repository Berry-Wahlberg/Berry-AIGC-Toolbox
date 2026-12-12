# Smart Folders: persisted rule-based collections (M21, ships in 0.8.0)

Labels: `enhancement`, `area:storage`, `area:ui`, `priority:p2`

Tracking: M21 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).

## Problem

Omera already has a capable query grammar — structured key-value tokens, numeric ranges, comparisons, quotes and the video facets — but a query lives only as long as the search bar text. A designer who has built a useful view ("wide images, cfg 5–8, rated 8+, Flux") has to retype it every session and cannot see it in the sidebar next to folders.

Eagle's own Smart Folders are one of the organizing habits the 1.0 import is meant to preserve, and there is no Omera equivalent to map them onto.

## Proposed outcome

Persisted Smart Folders, created from the current search query:

- A Smart Folder stores a query string, a name, a sort order and an optional icon.
- It appears in the sidebar under its own section, with a live count.
- Opening it runs the stored query through the existing parser and pagination path.
- Editing the query, renaming, duplicating and deleting are supported.
- An invalid or unparseable stored rule is shown as an error state for that folder only; it never breaks the sidebar.

## Design constraints

- **Reuse the existing grammar.** Do not invent a second query language. The parser in `crates/omera-domain/src/search_parser.rs` and the frontend mirror in `src/utils/search.ts` must stay in step, as their own comments require.
- Store the **query string**, not a normalized AST, so a Smart Folder keeps working when the grammar grows. Record the grammar version alongside it so a rule written before a breaking change can be flagged rather than silently misinterpreted.
- Counts must come from bounded aggregation and must not scan the whole library on every sidebar render.
- Results must route through the same keyset cursor pagination as normal search, so stacks, sorting and the virtualized grid behave identically.
- New commands require regenerating `docs/IPC_REFERENCE.md` and mirroring DTOs in `src/types.ts`.

## Acceptance criteria

- [ ] A Smart Folder can be created from the current query, persisted across restarts, renamed and deleted.
- [ ] Its sidebar count matches the number of rows the same query returns from the search bar.
- [ ] Pagination, stack collapse and sort order inside a Smart Folder match normal search results for the same query.
- [ ] An invalid stored rule shows an error state for that folder alone; the rest of the sidebar renders and other folders work.
- [ ] Counts update after an import, a capture or a rating change without restarting the app.
- [ ] p95 evaluation time on a 100k-item library is measured and recorded.
- [ ] Seven locales for every new string.

## Scope and dependencies

- Schema v20 adds the `smart_folders` table.
- Blocks nothing, but the capture and import flows both want to point at Smart Folders in their completion UI, so it should land before them in the same release.
- Estimate: 2.5 engineer-weeks. The grammar already exists; the work is persistence, sidebar integration, live counts and the invalid-rule path.
