# Chrome/Edge MV3 capture extension, distributed as a release asset (M22, ships in 0.9.0)

Labels: `enhancement`, `area:security`, `priority:p2`

Tracking: M22 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).
Distribution: [OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md §5.2](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md).

## Problem

Right-click capture is the acquisition feature the primary persona notices first. It needs a browser extension that talks to the local endpoint, and that extension has to be installable by a non-technical user without the desktop installer carrying it.

## Proposed outcome

A Chrome/Edge Manifest V3 extension that adds a context-menu entry on images with a destination submenu, saves the image to the local library through `/v1/capture`, shows a page toast with the outcome, and records the source page URL and title as provenance.

## Scope for v1

Images only. `Save link` and full-page or area page capture move to 1.1; site adapters are an open-ended tail and must not expand this release.

## Requirements

- **Context menu** on images, with a destination submenu populated from the library's folders (and Inbox by default).
- **Background fetch with fallback**: try the image directly; when the host blocks hotlinking or requires credentials, fall back to fetching through the page context, and report which path was used when both fail.
- **`srcset` handling**: capture the image the user actually right-clicked, honouring `srcset` and `<picture>` selection rather than always falling back to `src`.
- **Page toast** with saved/failed state and, on failure, the endpoint's error message.
- **Version handshake** with `/v1/capture`, surfacing "outdated extension" in the toast and in the app's Settings → Capture panel.
- **Fixed manifest `key`** so the extension ID survives reinstalls, directory moves and the later store migration. Pairing must not break when the folder moves.
- **Narrow permissions.** Request only the host permissions that work; justify every one in the store listing. Avoid `<all_urls>` if a narrower pattern suffices, and expect store review to ask.
- **No data leaves the machine.** The extension has exactly one network destination: `127.0.0.1`. Assert this in the manifest and in review.
- **CORS / Private Network Access** must be handled deliberately with the endpoint: explicit `Access-Control-Allow-Origin` for the extension origin, `Access-Control-Allow-Private-Network` handling, and preflight tests. This is the most common failure mode for extension → localhost designs and is called out as a risk in the 1.0 plan.
- **Packaging**: `omera-capture.zip` (fixed name for the in-app link) and `omera-capture-<version>.zip` (versioned), both with SHA-256 sums. These are **not installers**: `scripts/update-signing.mjs` signs only `.exe/.msi/.dmg/.AppImage/.deb/.rpm` and `scripts/release-update-assets.mjs` asserts exactly the three platform installers, so the zips need a separate publish step.
- **In-app install guide** in Settings → Capture: connection state, pairing code, fixed download link, and the three steps. Show the **resolved** `Documents/Omera Capture` path, because under macOS App Sandbox `~/Documents` is the container's Documents directory and a hard-coded path would send users somewhere the app cannot see.
- **UI languages**: en and zh-CN for v1. This is deliberately narrower than the app's seven-locale rule; state that explicitly so the release checklist does not treat it as a miss.

## Acceptance criteria

- [ ] Right-click save works end-to-end on both Chrome and Edge.
- [ ] A hotlink-protected image saves through the page-context fallback, and the toast says which path was used.
- [ ] An image selected through `srcset` saves the resolution the user right-clicked.
- [ ] A duplicate image follows the app's duplicate prompt rather than silently storing a second copy.
- [ ] A revoked token produces a clear failure toast, not a silent no-op.
- [ ] A 70 MiB file is rejected with the size error and nothing is partially written.
- [ ] Closing the app mid-save surfaces a connection error in the toast.
- [ ] After updating by replacing the extracted folder and reloading in `chrome://extensions`, the extension ID is unchanged and no re-pairing is required.
- [ ] The page toast and Settings both flag an outdated extension when the app raises its minimum version.
- [ ] The packaged zip unpacks and loads as an unpacked extension exactly as the in-app guide describes.

## Scope and dependencies

- Blocked on the capture endpoint contract being stable.
- Estimate: 3.5 engineer-weeks. This is the last workstream before qualification and the one with external review risk; the store submission is not a release gate, but the developer-mode warning is a real drop-off.
