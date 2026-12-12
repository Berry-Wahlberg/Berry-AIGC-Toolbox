# Omera 1.0 — Milestone Impact Assessment

Status: revised for the 2026-12-14 scheduling review.
Companion to [OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md](OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md)
(revised 2026-12-13). Baseline: `main` @ `4166558` (v0.7.1).

## 1. Conclusion

Yes, the milestones change materially. The current roadmap still says the next
implementation package is "the remaining pipeline depth under Milestone 17",
and that milestones 18–19 are next. The approved 1.0 scope is neither. Four
things must change:

1. Two new milestones carry the 1.0 scope, and the release itself becomes a
   milestone with no new features. The Inbox, previously an unowned connective
   piece, is now a workstream inside M21.
2. Milestones 18 and 19 move behind 1.0, with 19 first and 18 second.
3. The 1.0 work ships as **0.8.0 → 0.9.0 → 1.0.0**, not as a single jump from
   0.7.1. The intermediate releases are the dogfooding and update-matrix points
   the installed-update gate needs.
4. The README roadmap paragraph, the status SVG and the three translated
   READMEs are part of the same change — all four still describe the pre-0.7.1
   state.

The earlier assessment flagged one scope gap: the "reference to generation"
handoff was described as a connective piece but had no workstream. It is now a
1.0-workstream inside M22 (see §5). Three further gaps were found while
revising: the Inbox was also a connective piece with no workstream and now has
one inside M21; Eagle import requires `files.notes` and `files.source_url` at
0.8.0; and the clipboard duplicate check requires a stored content hash.

---

## 2. Existing milestones

| Milestone | Current state | Impact of the 1.0 plan | New target |
|---|---|---|---|
| M1–M14 | Complete | None | — |
| M15 — Video | Code complete; motion-score real-media measurement not recorded | The feature is shipped and marketed, so the measurement belongs in 1.0 hardening rather than staying an open debt. Budget 0.5 engineer-week. | 1.0 hardening (W23–W27) |
| M16 — Flux/SD3.5 + Civitai | Complete | None | — |
| M17 — ComfyUI studio | Three of three packages landed; pipeline depth pending (remote output transfer, reconnect replay, video/custom-node outputs, move pipelines, queue-worker isolation) | Not a 1.0 blocker. The 1.0 "send reference to ComfyUI" handoff uses the M17 submission path (`send_to_comfyui`), but it needs an image-upload step that does not exist yet — see §5. | Post-1.0 |
| M18 — LAN web companion | Planned | Deferred behind 1.0. It becomes cheaper after the capture endpoint exists (same loopback service and auth pattern, same `network.server` entitlement), but LAN binding, PIN auth and two-way sync are still a separate product. Do not let it expand 1.0. | Post-1.0, third |
| M19 — Color indexing and faceted analytics | Planned | Deferred behind 1.0, but it is the **first** post-1.0 item: the primary persona retrieves references by color. Eagle's `palettes` field is imported verbatim into item metadata and is not indexed in 1.0, so M19 can backfill without re-reading source libraries. | Post-1.0, first |
| M20 — Image compression | Delivered | None | — |
| Installed-update gate (#256) | Closed 2026-12-13 on the owner's report of installed updates on all three platforms, for the releases up to v0.7.1 | The 1.0 train starts a fresh ledger: 0.8.0 and 0.9.0 add real transitions (0.7.1 → 0.8.0 → 0.9.0 → 1.0.0, plus a skipped-version jump), and each tag must be accepted before the next is cut. | Per-release gate |
| Storage evolution | Baseline benchmarks only | The Smart Folder p95 measurement is already in 1.0 scope. The broader storage-evolution work stays post-1.0. | Post-1.0 |

Note: milestone numbers are identifiers, not order. M19 shipping before M18 is
acceptable and should be stated explicitly in the roadmap so contributors do
not assume numeric order.

---

## 3. New milestones

| Milestone | Contents | Release target | Exit criteria |
|---|---|---|---|
| **M21 — Library continuity** | Eagle `.library` import, Inbox for unfiled items, Smart Folders, folder-level tags, clipboard/drag ingest, v20 migration | **0.8.0** (W15) | 10k Eagle fixture imports clean; unfiled items visible in Inbox; Smart Folders live; tag inheritance correct; paste and drag work; source library byte-identical; signed artifacts published |
| **M22 — Reference capture** | Loopback capture endpoint, Chrome/Edge extension, v21 provenance, reference-to-ComfyUI handoff, extension packaging and install guide, macOS `network.server` entitlement | **0.9.0** (W22) | Right-click save works end-to-end on Chrome and Edge; endpoint binds on the notarized DMG; source URL and page title in the Inspector; extension zip and checksums published |
| **M23 — 1.0 qualification** | No new features: hardening, seven locales, reference→ComfyUI integration, M15 measurement, installer size, installed-update matrix, docs, release notes | **1.0.0** (W28) | All quality gates green with recorded evidence; the installed-update matrix is closed per platform for every named release |
| Store listing | Chrome Web Store, then Edge Add-ons | 1.0 + 2 weeks (W30) | Listed; same extension ID; no re-pairing |

Team Studio and the plugin system need identifiers when they are scheduled;
they are not milestones yet. Do not reserve numbers for them now.

---

## 4. Release train

| Release | Week | Content | Channel |
|---|---|---|---|
| 0.8.0 | W15 | M21 | **Normal release**, not prerelease |
| 0.9.0 | W22 | M22 | **Normal release**, not prerelease |
| 1.0.0 | W28 | Qualification only | Normal release |
| 1.0.x | W30+ | Store listing | Distribution, not a code release |

Why not jump 0.7.1 → 1.0.0:

- Fifteen weeks without a release breaks the project's current cadence and
  removes the dogfooding loop.
- The installed-update gate needs multiple signed successors and a
  skipped-version transition; the train provides both without manufacturing
  test builds.
- If M22 slips, 0.9.0 can ship with the endpoint and without the extension
  asset, and 1.0.0 still holds its date.

**Channel constraint.** The in-app updater reads GitHub's `releases/latest`
(`src-tauri/src/update_metadata.rs`), and that endpoint excludes prereleases.
Publishing 0.8.0 or 0.9.0 as a prerelease would make installed 0.7.1 clients
skip them entirely and would make 0.7.1 → 0.8.0 → 0.9.0 acceptance untestable.
The words "alpha" and "beta" belong in the release notes, not in the GitHub
prerelease flag. This applies to the extension's fixed
`releases/latest/download/` link for the same reason.

---

## 5. Gap found: reference-to-generation handoff

The plan's §2.2 lists "Reference to generation" as one of the four connective
pieces, but the original §3.1 had no workstream for it. Without it, 1.0 is
import plus capture plus organizing, which is parity work; the differentiator is
missing.

Two options were considered:

- **Add it to M22 (recommended, and now in scope).** A
  `Send to ComfyUI as input` action on a captured, imported or selected image.
  Scope: one menu action, an image upload to the ComfyUI input directory, node
  injection into the selected workflow, error handling, and a test. Estimate
  1.0 engineer-week.
- **Defer it to 1.1.** Then 1.0's launch story is "one library" but not yet
  "reference to render", and the primary persona's strongest reason to switch
  is postponed.

Recommendation stands: it is in 1.0. If the calendar cannot absorb the week,
cut folder tags from 1.0 rather than cutting the handoff.

**Correction to the earlier assessment.** The earlier text said this "reuses
the existing send-to-ComfyUI path". It does not. `send_to_comfyui`
(`src-tauri/src/commands.rs`) posts a workflow JSON to `/prompt`; there is no
image-upload call anywhere in the repository. The estimate of 0.5–1.0 week was
therefore about right, but the reason was wrong, and the work includes a new
upload path and node injection.

---

## 6. Documents to update in W1

| Document | Change |
|---|---|
| `docs/ROADMAP.md` | Add M21–M23; move M18/M19 to post-1.0 with explicit order; replace the "next package is M17 depth" paragraph; add the Eagle import and Inbox scope; recount completed milestones |
| `docs/ROADMAP.md` status graphic (`docs/screenshots/roadmap_status_{dark,light}.svg`) | Regenerate for the new state; the "14 complete / 2 planned" caption and the `Milestones 18–19` node are both stale |
| `README.md` roadmap section | Same facts as the roadmap; the paragraph naming M15/M17/M20 and "Milestones 18–19 cover the LAN web companion and color analytics" is stale |
| `README.ja.md`, `README.zh-CN.md`, `README.zh-TW.md` roadmap sections | Still caption the SVG as **v0.5.0 · 13 milestones · 17–19 planned**; regenerate with the English change |
| `docs/DELIVERY_ROADMAP.md` | Add Phase 7 — 1.0 scope and release train; mark Phase 5 stabilization complete except the installed-update gate |
| `docs/SIGNED_UPDATES.md` / `docs/RELEASING.md` | New tags, per-release acceptance ledger, the extension asset inventory (fixed name, versioned name, SHA-256), and the `network.server` entitlement change |
| `CHANGELOG.md` | 0.8.0, 0.9.0, 1.0.0 entries as they ship |
| `docs/VALIDATION_STATUS.md` | Record the M15 measurement and the installed-update matrix against 0.8.0/0.9.0/1.0.0 |
| `site/privacy.html` | §3 Network Communications and §4 macOS App Sandbox: loopback listener and extension permissions |
| `CLAUDE.md` | The IPC command count (currently "171") after new commands land; the architecture table after a new import module and endpoint crate appear |
| `docs/INGESTION_AND_STACKING.md` | Document the Eagle import as a fourth ingress path alongside link / managed / pipeline |

---

## 7. Risks of not changing the roadmap

- Contributors and agents read "next package is M17 depth" and start work that
  is not on the 1.0 path.
- The README and its three translations promise LAN and color analytics next;
  users and reviewers will expect them.
- The installed-update gate stays abstract ("install the next version") instead
  of being executable against named releases.
- The 1.0 scope lives only in a planning document, not in the repository's
  source of truth, so it will drift.

---

## 8. Decisions requested at the review

1. Approve M21 (0.8.0), M22 (0.9.0), M23 (1.0.0) and the release train.
2. Approve moving M19 to first post-1.0 and M18 to third.
3. Confirm the reference→ComfyUI handoff is in M22 at 1.0 engineer-week,
   including the new image-upload path.
4. Approve the multi-folder Eagle mapping (first folder + folder tags for the
   rest) rather than a `file_folders` join table.
5. Approve the W1 documentation update, including the roadmap status SVG and
   the three translated READMEs.
6. Confirm that installed-update acceptance is recorded against 0.8.0, 0.9.0
   and 1.0.0, not against a single release, and that neither 0.8.0 nor 0.9.0 is
   published as a prerelease.
