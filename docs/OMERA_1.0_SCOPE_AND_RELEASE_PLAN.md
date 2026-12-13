# Omera 1.0 — Scope & Release Plan

Status: **Revised for scheduling review** (2026-12-13). Supersedes the
2026-12-13 draft circulated for review; the substantive corrections are listed
in §14 so the review can check them directly.

Owner: BerryUIKI. Baseline: `main` @ `4166558` (v0.7.1, trunk-based).

This document freezes the 1.0 scope. Anything not listed under "In scope" is
deferred by default and needs owner sign-off to enter the release.

---

## 1. Summary

1.0 turns Omera from a generation gallery into **one library from reference to
render**, and its switching feature is **importing an existing Eagle library**.

- Primary persona: **designers who use ComfyUI and already keep references in
  Eagle**. Secondary: heavy ComfyUI users, and designers who only collect
  references today.
- Positioning: `From reference to render, one library.` Not a competitor
  alternative, and not a ComfyUI front end.
- Scope: **Eagle `.library` import**, Smart Folders, folder-level tags,
  clipboard/drag ingest, a loopback capture endpoint, and a Chrome/Edge
  extension distributed as a separate GitHub release asset.
- Release shape: one tag ships the app installers plus the extension zip. Store
  submission follows within two weeks and does not gate 1.0.
- Indicative effort: **22.5 engineer-weeks**; solo calendar **28 weeks to the
  1.0 tag** (26–31 with uncertainty). A second engineer on the capture
  workstream brings it to **W21**.
  See §4 — the earlier 18.5 / 16–20 figures did not close, and neither did a
  later 21.5 figure that left the Inbox unbudgeted.

---

## 2. Product positioning and target users

### 2.1 Users

| Segment | Current pain | What 1.0 gives them |
|---|---|---|
| Designers using ComfyUI (primary) | References live in Eagle and browser folders, outputs live in output folders, prompt and model context is lost on export | Eagle references and generations in one library; source URL and generation parameters side by side; references can be sent straight to ComfyUI |
| Heavy ComfyUI users (secondary) | Tens of thousands of outputs; prompts survive, but filtering and comparison are slow | Large-library performance, structured retrieval, stacks and comparison |
| Reference-only designers (secondary) | Existing tools do not understand generation metadata; collecting and generating are separate systems | Right-click capture plus a shared organizing grammar; a natural path into generation later |

### 2.2 The four connective pieces

These only exist because both workstreams ship together:

1. **One Inbox** — web captures, ComfyUI outputs, imported uncategorized items,
   and dropped files land in the same triage queue.
2. **Two-way provenance** — the Inspector shows where an image came from
   (source URL) and how it was generated (prompt, seed, model, workflow).
3. **Reference to generation** — a captured or imported reference can be sent
   to ComfyUI as an input or ControlNet reference in one action.
4. **One organizing grammar** — Smart Folders and folder tags apply to both
   references and generations.

The earlier draft described the Inbox as a connective piece without a
workstream. It is now a line item in §3.1 and has its own issue, because in the
three Eagle libraries sampled while revising this plan (142, 572 and 36 items)
**18–61% of items belong to no folder at all**. Unfiled imports are the normal
case, so the Inbox is a functional requirement of import, not a nice-to-have.

---

## 3. Scope

### 3.1 In scope

| Workstream | Deliverable | Effort (eng-weeks) | Priority | Depends on |
|---|---|---:|---|---|
| Eagle import | Read-only `.library` parsing, preview, field mapping, idempotency, rollback | 5.5 | P0 | v20 schema |
| Inbox | One triage queue for unfiled imports, captures, ComfyUI outputs and drops | 1.0 | P0 | Eagle import |
| Smart Folders | Persisted rule-based collections using the existing query grammar; sidebar counts; live refresh | 2.5 | P0 | v20 schema |
| Folder tags | Folder-level tags, opt-in inheritance, bulk rename/merge/delete | 2.0 | P1 | v20 schema |
| Clipboard / drag | Paste image or file list, drop onto gallery, destination picker, hash dedupe | 1.0 | P1 | v20 schema (dedupe index) |
| Capture endpoint | Loopback `127.0.0.1` service, pairing token, `/v1/capture`, 64 MiB cap, SSRF guard | 2.5 | P1 | HTTP dependency, macOS entitlement |
| Browser extension | Chrome/Edge MV3, right-click image save, destination submenu, page toast, provenance | 3.5 | P1 | Capture endpoint |
| Reference → ComfyUI | Send a selected or captured image to ComfyUI as an input/ControlNet reference | 1.0 | P1 | Reference image upload path |
| Release qualification | Installed-update matrix per release, installer size budget, signing, docs | 3.0 | Gate | All above |
| M15 motion measurement | Record the outstanding real-media motion-score validation | 0.5 | Gate | — |

Total: **22.5 engineer-weeks**.

Changes from the earlier draft, each explained in §14: import moved 4.0 → 5.5
(Eagle-specific work, not the already-complete `berry.db` migration);
reference→ComfyUI handoff, previously an unowned gap, is now a 1.0 line item at
1.0; the M15 measurement is counted instead of left off the ledger.

### 3.2 Out of scope for 1.0

| Deferred item | Reason | Target |
|---|---|---|
| Color indexing and palette search (M19) | Does not belong on the 1.0 critical path, but it is the primary retrieval path for designers. Eagle's `palettes` field is imported **verbatim into item metadata and not indexed**, so M19 can backfill without re-reading source libraries. | First after 1.0 |
| Batch web capture, full-page and area screenshots | Site adapters are an open-ended tail | After the extension stabilizes |
| LAN web companion (M18) | Half a server product: LAN binding, PIN auth, bidirectional sync | Third |
| Team Studio / multi-database collaboration | Needs permissions, conflict handling, migration; wait for real team demand | Fourth |
| Plugin system / plugin centre | Freezing contracts before they are stable is costly | Last |
| Eagle → Omera write-back or two-way sync | Omera never writes to a `.library`; the format is Eagle's private on-disk schema | Never |
| 106-format and design-source preview (PSD/AI/Sketch/Figma/3D/fonts) | Off the product's core line | Never |
| Built-in cloud sync and team permissions | Existing S3/WebDAV snapshots cover the need | Never |
| Freeform canvas / moodboard | Different category | Never |
| Visual replication of a competitor's UI | Brand and legal risk | Never |

### 3.3 Success criteria (no telemetry required)

- A 10,000-item Eagle library imports with folder nesting, tags, ratings,
  notes, and source URLs spot-checkable.
- Import is idempotent: re-running it on the same library adds no duplicate
  records, and the source `.library` is byte-identical afterwards.
- Right-click capture lands in the library within two seconds; the gallery
  refreshes without a restart; the Inspector shows the source page.
- Smart Folder p95 evaluation on a 100k-item library is measured and recorded.
- Installer size stays inside the enforced budget (`scripts/installer-budget.mjs`:
  25 MiB NSIS/DMG, 40 MiB MSI/DEB/RPM, 120 MiB AppImage) after adding the HTTP
  service, with the delta recorded.

---

## 4. Work breakdown and schedule

### 4.1 Assumptions

- One full-time engineer (owner) plus AI-assisted implementation; review
  capacity is the bottleneck, not typing.
- Small PRs against `main`; one logical change per PR; no long-lived branches.
  The repository is trunk-based as of #454 — `dev` no longer exists and is
  archived as the tag `archive/dev-final`.
- Calendar dates are set at the scheduling review; the weeks below are relative
  to kickoff (W1).
- Estimates carry roughly ±30% uncertainty until the schema, Eagle mapping and
  endpoint designs are reviewed in W1.
- **Review utilization is 0.85.** Calendar is effort ÷ 0.85, rounded up, because
  review turnaround, CI waits and rework consume roughly one day in seven.

### 4.2 Effort-to-calendar arithmetic

The earlier draft placed 18.5 engineer-weeks inside a 17-week solo window
(W2–W18) and simultaneously excluded W1 and W19. That assignment cannot close.
At 0.85 utilization, 22.5 engineer-weeks is 26.5 calendar weeks of work, and the
mobilize week is on top. Rounding each workstream up to whole weeks would add
another six weeks of dead time, so the phases below are allocated in proportion
and share boundaries.

| Phase | Weeks (solo) | Workstreams | Exit criteria |
|---|---|---|---|
| 0 — Mobilize | W1 | Scope freeze, v20/v21 schema design review, Eagle field-mapping review, endpoint threat model, release checklist, fixture plan | Designs approved; no open scope questions |
| 1 — Inbound and structure | W2–W15 | Eagle import (W2–W7), Inbox (W8), Smart Folders (W9–W11), folder tags (W12–W13), clipboard/drag (W14–W15) | **Alpha**: 10k Eagle fixture imports cleanly; unfiled items land in Inbox; Smart Folders update live; folder tags inherit correctly; paste and drag work |
| 2 — Capture | W16–W22 | Capture endpoint (W16–W18), extension (W19–W22) | **Beta**: right-click save end-to-end on Chrome and Edge, including hotlink and duplicate paths |
| 3 — Hardening | W23–W27 | Reference→ComfyUI handoff, M15 measurement, seven locales, installer size measurement, security review, regression, docs, installed-update matrix at the 0.9.0 boundary | **Release candidate**: all gates green, evidence recorded |
| 4 — Release | W28 | Sign, publish, verify, publish extension zip and checksums | 1.0 live |
| 5 — Store | W30 | Chrome Web Store, then Edge Add-ons | Listed; no re-pairing required |

Solo total: **28 weeks to the 1.0 tag**. With ±30% estimate uncertainty that is
**26–31 weeks**, and the store listing lands two weeks after the tag.

Critical path: **import → Smart Folders → capture endpoint → extension →
qualification**. Import is first because it is the switching moment and the
longest single item; the extension is last because it depends on a stable
endpoint and carries external review risk. Inbox is deliberately scheduled
immediately after import: it is small, and the import cannot be judged a success
without it.

Capacity check:

| Workstream | Eng-weeks | Weeks (solo) |
|---|---:|---:|
| Eagle import | 5.5 | 6 |
| Inbox | 1.0 | 1 |
| Smart Folders | 2.5 | 3 |
| Folder tags | 2.0 | 2 |
| Clipboard / drag | 1.0 | 2 |
| Capture endpoint | 2.5 | 3 |
| Extension | 3.5 | 4 |
| Reference → ComfyUI | 1.0 | 2 |
| Release qualification | 3.0 | 4 |
| M15 measurement | 0.5 | 1 |
| **Total** | **22.5** | **28** |

### 4.3 Accelerated option (second engineer on capture)

If a second engineer owns the capture endpoint, the extension and the
reference→ComfyUI handoff, the owner's own chain is 15.5 engineer-weeks and the
release lands around **W21**.

| Phase | Weeks (accelerated) | Owner | Second engineer |
|---|---|---|---|
| 0 — Mobilize | W1 | Scope, schema | Reviews endpoint threat model |
| 1 — Inbound and structure | W2–W15 | Eagle import, Inbox, Smart Folders, folder tags, clipboard | Endpoint W8–W11, extension W12–W17 |
| 3 — Hardening | W16–W19 | Reference→ComfyUI, M15 measurement, qualification | Bug-fix support, extension rework |
| 4 — Release | W21 | Sign, publish, verify | Extension asset, store paperwork |

This is the recommended staffing if the calendar is fixed. It buys seven weeks,
because the owner's chain (import → Inbox → Smart Folders → tags → clipboard)
is the long pole, not capture. The second engineer's work must not touch the
owner's files, or the saving disappears in merge conflicts.

### 4.4 If the calendar is fixed and cannot move

Staged release: ship **1.0 without capture** at **W16** (Eagle import, Inbox,
Smart Folders, folder tags, clipboard), then **1.1 with capture** six weeks
later. This is a fallback, not the plan: it delays the acquisition feature the
primary persona notices first.

The W16 date still includes the W1 mobilize week and five weeks of
qualification, because a release without installed-update evidence is not a 1.0
(§13). The earlier draft's W12 did not include either and could not have been
honest.

---

## 5. Release shape

### 5.1 Artifacts

One tag publishes:

- Signed installers: Windows x64 (NSIS, MSI), macOS Apple Silicon (DMG), Linux
  x64 (AppImage, DEB, RPM), each with `.minisig` — the same five-format,
  seven-file inventory that v0.7.1 shipped.
- `omera-capture.zip` — fixed name for the in-app link.
- `omera-capture-<version>.zip` — versioned archive.
- SHA-256 for both extension zips.
- Seven-language release notes.

Release tooling constraint: `scripts/update-signing.mjs` signs only paths
matching `/\.(exe|msi|dmg|AppImage|deb|rpm)$/`, and
`scripts/release-update-assets.mjs` asserts exactly the three platform
installers plus its own `.minisig` list. **The extension zip must therefore be
published by a separate step**, or `verify`/`requireCoverage` will reject the
release. Add the zip upload to the `Publish release` job, not to
`release-update-assets.mjs`.

### 5.2 Extension distribution

The extension is **not** bundled in the installer.

- In-app `Settings → Capture` shows connection state, pairing code, the fixed
  download link, and a three-step install guide.
- Fixed link:
  `https://github.com/BerryUIKI/Omera/releases/latest/download/omera-capture.zip`
  This link is only correct while a stable release is the *latest* release. See
  §5.5 — it breaks for the duration of any prerelease.
- Install steps:
  1. Download the zip and extract to `Documents/Omera Capture` (not the
     Downloads folder).
  2. Open `chrome://extensions`, enable Developer mode, choose **Load
     unpacked**, select that folder.
  3. Enter the pairing code in the app.
- The app compares the download against the published SHA-256 in the release
  notes; it does not execute anything from the zip.
- `manifest.json` carries a fixed `key` so the extension ID survives
  reinstalls, directory moves, and the later store migration.

### 5.3 Endpoint contract

- Bind `127.0.0.1` only; no LAN binding, no cloud relay.
- Versioned path `/v1/capture`; bytes (multipart) or URL.
- Per-install pairing token, revocable, with last-used time in Settings.
- **The token is stored in the OS credential store, not `config.json`.** The
  repository already has this mechanism: `src-tauri/src/config_store.rs` keeps
  secrets in the keyring and writes a `keyring:<uuid>` reference into the
  config file. A capture token must use it, otherwise it lands in configuration
  exports and in cloud snapshot backups.
- 64 MiB cap, content-type sniffing, SSRF guard for URL fallback, no
  client-supplied paths.
- Version handshake: the extension reports its version; the endpoint returns the
  minimum supported version; the page toast and Settings both flag an outdated
  extension.
- Update path: replace the extracted folder with the new zip, then **Reload**
  in `chrome://extensions`.

### 5.4 macOS App Sandbox (missing from the earlier draft)

`src-tauri/Entitlements.plist` enables `com.apple.security.app-sandbox` and
grants only `files.user-selected.read-write` and `network.client`. That file is
referenced by `tauri.conf.json` → `bundle.macOS.entitlements`, so it applies to
the shipped DMG, not only to the Mac App Store build.

A loopback HTTP listener under the App Sandbox needs
`com.apple.security.network.server`. Without it the capture endpoint will fail
to bind on the notarized DMG build, which is the primary distribution channel.

Also relevant under sandbox:

- The guide's fixed path `Documents/Omera Capture` is inside the container; in
  the sandbox the app resolves `~/Documents` to its container Documents
  directory. The in-app guide must show the **resolved** path, not a
  hard-coded `~/Documents`, or users will extract somewhere the app cannot see.
- The extension writes to the library over HTTP, so the app does not need
  read access to that folder — only to the user-selected managed vault and the
  incoming bytes.
- Adding `network.server` is a permanent attack-surface change for every user,
  including those who never enable capture. Gate the listener on the pairing
  feature being enabled, and keep it bound to `127.0.0.1`.

Decision: add `network.server` in the same PR as the endpoint, behind an
explicit Settings toggle that defaults to off, and record the entitlement change
in `SIGNED_UPDATES.md` and `site/privacy.html` §4 (macOS App Sandbox &
Permissions).

### 5.5 Release channel constraint

The in-app updater reads `https://api.github.com/repos/BerryUIKI/Omera/releases/latest`
(`src-tauri/src/update_metadata.rs`). GitHub's `latest` endpoint **excludes
prereleases**. Therefore:

- **0.8.0 and 0.9.0 must be published as normal releases, not prereleases.**
  Marking them "alpha"/"beta" in prose is fine; marking them prerelease in
  GitHub is not, because installed 0.7.1 clients would then never see them and
  the 0.7.1 → 0.8.0 → 0.9.0 → 1.0.0 acceptance path becomes untestable.
- The extension's fixed `releases/latest/download/` link inherits the same
  constraint.

### 5.6 Store submission

- Submit to Chrome Web Store within two weeks of 1.0; Edge Add-ons next.
- Same `key`, same zip; the extension ID does not change and users do not
  re-pair.
- `site/privacy.html` must state that the app listens on loopback and that the
  extension can read page URLs and images, before submission.
- Store review does not gate 1.0, but it is the conversion lever: the
  developer-mode startup warning is a real drop-off for non-technical users.

---

## 6. Eagle library import (`<name>.library`)

This section did not exist in the earlier draft, which described "read-only
`.library` parsing" without defining the format. The format below was verified
against three real Eagle 4.0.0 libraries rather than assumed.

### 6.1 On-disk layout

```
MyLibrary.library/
├── metadata.json          # library-level: folders (nested), smartFolders,
│                          #   tagsGroups, quickAccess, applicationVersion
├── tags.json              # { "historyTags": [...], "starredTags": [...] }
├── saved-filters.json     # saved filter definitions (array)
├── mtime.json             # sync bookkeeping
├── actions.json
├── backup/
└── images/
    └── <ITEMID>.info/
        ├── metadata.json  # per-item metadata
        ├── <original>.<ext>
        └── <original>_thumbnail.png
```

### 6.2 Per-item fields observed

`id`, `name`, `ext`, `size`, `width`, `height`, `btime`, `mtime`,
`modificationTime`, `lastModified`, `folders[]` (folder IDs), `tags[]`,
`url`, `annotation`, `star`, `palettes[]`, `isDeleted`, `deletedTime`,
`noThumbnail`, and video-only `duration`, `resolutionWidth`, `resolutionHeight`.

Library-level folders are a **tree**: each node carries `id`, `name`,
`description`, `children[]`, `tags[]`, `icon`, `iconColor`, `password`,
`passwordTips`, `modificationTime`.

### 6.3 Field mapping

| Eagle | Omera | Notes |
|---|---|---|
| folder tree (`children`) | folder records with parent relationship | Omera `folders` is path-based; import materializes the tree as nested paths |
| `folders[]` on an item | `files.folder_id` | Eagle allows multiple; see §6.4 |
| `tags[]` (plain names) | `tags` + `file_tags` | Eagle 4 may store IDs in some libraries; resolve names when they are names, else keep the raw token |
| `star` (0–5, or null) | `files.rating` (1–10, or null) | **Scale difference**: map `star × 2`; `star` 0/null → null |
| `annotation` | `files.notes` (**new column, v20**) | Plain text, may contain newlines |
| `url` | `files.source_url` (v21) | Present on nearly every web-sourced item |
| `isDeleted` / `deletedTime` | skipped, reported | Do not import trashed items |
| `palettes[]` | item metadata JSON, not indexed | Backfill target for M19 |
| `_thumbnail.png` | regenerated internally | Do not reuse Eagle thumbnails; tier and cache budgets differ |
| `password` / `passwordTips` | reported as unsupported | Encrypted folders are out of scope |

### 6.4 Multi-folder items — decision required

Eagle items can belong to several folders; Omera's `files` table has a single
`folder_id`. None of the three sampled libraries contained a multi-folder item,
but the format permits it and other users' libraries will.

Recommended mapping (least surprising, fully reversible, no new join table):

- Import once into the **first** folder in `folders[]` as the primary folder.
- Apply a **folder tag** named after each additional folder, so the extra
  memberships remain visible and searchable through the 1.0 folder-tag feature.
- Report the remapping in the import preview, per item.

Alternative, if exact membership matters more than shipping date: add a
`file_folders` join table in v20 and make `files.folder_id` a derived primary.
That touches search, sidebar counts and every folder-scoped query, and is not in
the 5.5-week estimate.

### 6.5 Import rules

- **Read-only source.** Open the `.library` for reading, never write, and
  record a source fingerprint before and after; abort if it changed.
- **Preview before write**, per item counts by status (imported, skipped,
  unsupported, duplicate).
- **Idempotent.** Key re-runs on the Eagle `id`, stored in item metadata, so a
  second run updates rather than duplicates.
- **Resumable or rolled back.** An interrupted import leaves either the
  previous or the new state, never a partial one.
- **Managed vault only.** Files are copied into the managed vault; the source
  library is never modified and never becomes a linked folder by accident.
- **Unsaved/uncategorized items land in Inbox** — 18–61% of items in the
  sampled libraries had no folder at all.

---

## 7. Data model and migrations

Two append-only migrations, reviewed in W1:

- **v20 — organization** (must also carry what import writes, or 0.8.0 cannot
  ship):
  - `folders.parent_id` (nullable, self-referencing) or an explicit
    `parent_path` for the Eagle tree.
  - `folders.inherit_tags` flag.
  - `folder_tags` join table.
  - `smart_folders` table (name, query string, sort, icon).
  - `files.notes` — the Eagle `annotation` target.
  - `files.content_hash` (nullable, indexed) — required by the clipboard/drag
    duplicate check; the existing hash in `omera-scan/src/pipeline.rs` is
    computed per pipeline harvest and is not stored on `files`.
- **v21 — capture provenance**: nullable `files.source_title`,
  `files.captured_at`, `files.capture_channel`. `files.source_url` lives here
  too, **but v20 must also add it**, because Eagle import writes URLs at 0.8.0,
  a release earlier than capture. Recommended: put `source_url` in v20 and note
  it in v21 as already present rather than adding a column twice.

Rules:

- Never edit an applied migration.
- New configuration fields need compatible defaults in both
  `src/utils/config.ts` and Rust `AppConfig` (`src-tauri/src/commands.rs`).
- New IPC commands require regenerating `docs/IPC_REFERENCE.md`.
- Import and capture write only inside the managed vault; external linked
  folders stay read-only on disk.
- `files.rating` is documented as 1–10 and written through
  `set_file_rating`; the import must clamp to that range, not write Eagle's
  0–5 directly.

---

## 8. Quality gates

Every change — this is the exact set enforced by
[.github/workflows/ci.yml](../.github/workflows/ci.yml), not a paraphrase:

```
pnpm build                                              # vue-tsc --noEmit + vite build
pnpm run test:stack
node scripts/generate-ipc-reference.mjs --check
node scripts/generate-release-notes.mjs --check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p omera --bin verify-update
node scripts/test-update-signing.mjs
```

On Windows CI additionally runs `cargo test -p omera-comfy -- --nocapture`
before the workspace build.

Release-specific:

- Installed-update matrix recorded **against each named release** —
  0.7.1 → 0.8.0 at W15, 0.8.0 → 0.9.0 at W22, 0.9.0 → 1.0.0 at W28, plus a
  skipped-version transition — on Windows x64, macOS aarch64, Linux x64.
- Installer size measured against the enforced budget in
  `scripts/installer-budget.mjs`.
- Seven locales present for every new user-facing string.
- Source Eagle library byte-identical after import; no source mtime changes.
- Extension manual matrix: Chrome and Edge; hotlink-protected image; `srcset`
  selection; duplicate; revoked token; 70 MiB file; app closed mid-save.
- No writes to external linked folders in import, capture, or tag operations.
- Capture endpoint verified bindable on the **notarized DMG** build, not only
  in a dev build — this is the §5.4 entitlement check.

---

## 9. Risks

| Risk | Trigger | Mitigation |
|---|---|---|
| Eagle format drifts between versions | Eagle 3 vs 4 store tags as names vs IDs; `mtime.json` appears only in 4 | Version-gate the reader on `applicationVersion`; keep the mapping in one module; fixture all three sampled libraries plus a synthetic 10k fixture |
| Multi-folder items cannot be represented | Eagle allows many folders per item, Omera has one | §6.4 mapping, reported per item; join table only with sign-off |
| Rating scale is silently wrong | Eagle is 0–5, Omera is 1–10 | Explicit `star × 2` mapping with a unit test; assert clamp on write |
| Developer-mode warning causes drop-off | Chrome shows "Disable developer mode extensions" on startup | Store submission within two weeks; make the in-app guide foolproof |
| Extracted folder deleted, extension disappears | User extracts into Downloads and cleans up | Fixed directory in the guide; show the resolved path in Settings |
| Version drift breaks capture silently | App updates, extension does not | Version handshake plus explicit update steps |
| Extension ID changes and pairing breaks | `key` missing, or reinstall from a different folder | Fixed `key`; token is the primary auth, origin check is defense in depth |
| Capture endpoint cannot bind on macOS | Missing `network.server` entitlement under App Sandbox | Add the entitlement with the endpoint; verify on the notarized DMG |
| Pairing token leaks through backup or config export | Token stored in `config.json` | Store it via `config_store.rs` keyring mechanism with a `keyring:` reference |
| 0.8.0/0.9.0 published as prereleases | Someone marks them prerelease for signalling | §5.5: they must be normal releases; the updater's `latest` endpoint ignores prereleases |
| Installer exceeds budget | `axum` + `tower` added | Measure before merge; fall back to `tiny_http`, not a hand-rolled parser |
| CORS / Private Network Access blocks the extension | MV3 service worker calling `127.0.0.1` | Cover in the W1 threat model: explicit `Access-Control-Allow-Origin` for the extension origin, `Access-Control-Allow-Private-Network` handling, and preflight tests |
| Chrome Web Store review delays `<all_urls>` | Permission justification rejected | Request the narrowest host permissions that work; keep the store listing out of the release gate |
| Solo capacity and review bottleneck | Two workstreams in one window | Small PRs, explicit acceptance, extension release decoupled from app |
| Over-promising in launch copy | Marketing says "one-click capture" | Launch copy states capture requires a manual extension install |

---

## 10. Post-1.0 sequence

| Order | Item | Rationale |
|---|---|---|
| 1 | Color indexing and palette search (M19) | Designers retrieve references by color; Eagle `palettes` are already captured, so this backfills without re-reading source libraries |
| 2 | Extension expansion: batch save, full-page and area screenshots | The extension already exists; site adapters are the long tail |
| 3 | LAN web companion (M18) | Tablet review is valuable, but LAN binding, PIN auth and two-way sync are half a server product |
| 4 | Team Studio / multi-database collaboration | Needs permissions, conflicts, migration; wait for real team demand |
| 5 | Plugin system / plugin centre | Wait for IPC and user base to stabilize |

Two rules: do not pre-build schema for deferred items, but leave extension
points in the query layer; and deferred work still carries permanent
maintenance once started (store review, site adapters, auth and ports).

---

## 11. Decisions locked

1. **Scope frozen** at the eight workstreams in §3.1 plus the release gate. New
   requests default to post-1.0.
2. **Import target is an Eagle `.library`**, not the already-completed
   `berry.db` → `omera.db` migration. The two share the receipt and rollback
   machinery in `src-tauri/src/legacy_migration.rs` but are separate readers.
3. **Migration order**: v20 organization (including `files.notes`,
   `files.source_url`, `files.content_hash`), v21 capture provenance.
4. **Endpoint stack**: `axum` + `tower`, with a hard installer-size gate;
   fallback is `tiny_http`, not a hand-written HTTP parser.
5. **Extension v1** saves images only. `Save link` and page capture move to 1.1.
6. **Store publisher**: project owner. The privacy policy is updated before
   submission; the target is 1.0 + 2 weeks.
7. **0.8.0 and 0.9.0 are normal releases**, never prereleases (§5.5).

---

## 12. Open items for the scheduling review

| Item | Owner | Needed by |
|---|---|---|
| Kickoff date and calendar mapping | Owner | Review meeting |
| Staffing: solo or second engineer on capture | Owner | Review meeting |
| Multi-folder Eagle items: first-folder+tag mapping, or join table (§6.4) | Owner | W1 |
| Review cadence and reviewer availability | Owner | W1 |
| Store account and privacy-policy review | Owner | 1.0 + 1 week |
| Whether to publish an alpha build at W15 for dogfooding | Owner | W11 |

---

## 13. Definition of done (per workstream)

- **Eagle import**: 10k synthetic fixture plus all three sampled real libraries;
  preview before write; idempotent re-run keyed on Eagle id; interrupted import
  resumable or rolled back; unsupported items (encrypted folders, trashed items,
  non-media) reported; source byte-identical; rating scale mapped and tested;
  unfiled items visible in Inbox.
- **Smart Folders**: CRUD, persistence, live counts, pagination and stack
  correctness, invalid-rule handling, p95 recorded, seven locales.
- **Folder tags**: folder filtering, opt-in inheritance exactly once, bulk
  rename/merge/delete, no retroactive changes without confirmation, no disk
  writes.
- **Clipboard / drag**: paste outside inputs, 1 and 50 file drops, cancel
  leaves no partial records, duplicate prompt via `files.content_hash`,
  keyboard-accessible destination.
- **Capture endpoint**: pairing, revocation, credential-store token storage,
  size/type validation, SSRF guard, duplicate hash, managed-vault-only writes,
  version handshake, bindable on the notarized DMG, tests.
- **Extension**: context menu, destination submenu, background fetch with
  fallback, page toast, source metadata, fixed `key`, en + zh-CN UI, packaged
  zip.
- **Reference → ComfyUI**: upload the reference to the ComfyUI input directory,
  inject it into the selected workflow as an input or ControlNet image, surface
  endpoint errors, one regression test against local protocol fixtures.
- **Release**: all §8 gates green with recorded evidence.

---

## 14. Change log against the reviewed draft

| # | Draft said | Corrected to | Why |
|---|---|---|---|
| 1 | PRs target `dev` | PRs target `main` | #454 made the repository trunk-based; `dev` is archived as `archive/dev-final` |
| 2 | Clippy `--workspace`; five-command gate list | `--all-targets`; the nine commands CI actually runs | The stated gate was looser than the enforced one |
| 3 | "Read-only `.library` parsing", 4.0 weeks, unformatted | Eagle 4 format documented in §6, 5.5 weeks | The completed migration is `berry.db`, not Eagle; Eagle is new work |
| 4 | §3.3 required notes and source URLs, which had no column | v20 adds `files.notes` and `files.source_url`; §7 explains the ordering | Import cannot meet its own acceptance criteria otherwise |
| 5 | Reference→ComfyUI was a "connective piece" with no workstream | 1.0-week workstream in §3.1 | An unowned differentiator is a scope gap |
| 6 | Handoff "reuses the existing send-to-ComfyUI path" | Does not; `send_to_comfyui` posts workflow JSON to `/prompt`, there is no image upload | The estimate was right, the reuse claim was not |
| 7 | 18.5 eng-weeks, solo 16–20 weeks, accelerated 12–14 | 22.5 eng-weeks, solo 28 weeks to tag, accelerated W21 | Effort did not fit the stated calendar at any utilization. 22.5 because the Inbox, previously an unbudgeted connective piece, is now its own 1.0 workstream |
| 8 | Qualification only at W17–W18 | Installed-update evidence at each named release | A broken 0.8.0 discovered at W17 has no repair window |
| 9 | No macOS sandbox treatment | `network.server` entitlement, resolved-path guide, default-off toggle | Capture would not bind on the notarized DMG |
| 10 | No channel constraint | 0.8.0/0.9.0 must not be prereleases | `releases/latest` excludes prereleases, which would break the acceptance path |
| 11 | Token storage unspecified | Keyring via `config_store.rs` | Otherwise it lands in config exports and cloud snapshots |
| 12 | No CORS/PNA risk | Risk row plus W1 threat-model item | The most common failure mode for extension→localhost |
| 13 | v20 had no dedupe index; "hash dedupe" unlanded | `files.content_hash` in v20 | Clipboard duplicate detection had no storage |
| 14 | Extension "en + zh-CN" vs "seven locales for every string" | §8 scopes seven locales to app strings; extension stays en + zh-CN | Two requirements contradicted each other |

| 15 | Inbox was a connective piece with no workstream | 1.0-workstream in §3.1 and §4 | With 18–61% of sampled Eagle items unfiled, import cannot be judged a success without it |
| 16 | Handoff was scheduled inside hardening with a stale 0.5–1.0 estimate | 1.0 week, against the corrected upload-path analysis | It has its own issue; the earlier estimate was right, the "reuse" reason was not |

Deliberately **not** changed: the product positioning, the four connective
pieces, the out-of-scope table, the installer-size budgets (they match
`scripts/installer-budget.mjs` exactly), the "extension is not in the installer"
decision, the fixed manifest `key`, and the 0.8.0 → 0.9.0 → 1.0.0 release train
shape. Those hold up.
