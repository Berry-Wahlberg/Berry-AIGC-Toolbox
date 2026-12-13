# Omera Capture (browser extension)

Right-click an image on any page and save it into your Omera library. The
extension talks to exactly one address — `http://127.0.0.1:<port>` — and nothing
it sees is sent anywhere else.

This folder is the unpacked extension. It is **not** an installer and is not
built by the desktop installer; it ships as a release asset (`omera-capture.zip`)
that a user unzips and loads.

## Install

1. In Omera, open **Settings → Capture**, turn on capture, save, and create a
   pairing token. Copy it.
2. Download `omera-capture.zip` from the latest release.
3. Unzip it into a folder you keep, then in Chrome or Edge open
   `chrome://extensions`, turn on **Developer mode**, choose **Load unpacked**,
   and select the unzipped folder.
4. Open the extension's popup, paste the pairing token, and pick a destination.

The same steps appear in-app with the resolved folder path, because under macOS
App Sandbox `~/Documents` is the app's container and a hard-coded path would
point somewhere the app cannot read.

## What it does

| Action | Result |
|---|---|
| Right-click an image → **Save image to Omera** → a destination | The image is saved there, or to the Inbox |
| Already in the library | The existing item is used; choose **Save another copy** in the popup to store a second one |
| Host blocks direct fetch | The bytes are fetched through the page and the toast says so |

The saved name, source page URL and page title become the item's provenance.

## Permissions, and why each one exists

- `contextMenus` — the right-click entry; there is no other entry point.
- `storage` — the pairing token, port and destination. Local to this profile.
- `activeTab` + `scripting` — resolve the `srcset` selection the user actually
  right-clicked, and inject the toast. Both are used only after a right-click.
- `notifications` — the outcome when the page refuses injection (`chrome://`
  pages, the Web Store).
- `host_permissions: http://127.0.0.1/*` — the only network destination.

There is no `<all_urls>`, no `tabs`, and no persistent content script.
`scripts/package-extension.mjs` refuses to package a manifest that widens any of
this, and `tests/extension-package.test.mjs` asserts it.

## The extension id

`manifest.json` carries a fixed `key`, so the id is stable across re-packs,
directory moves and a later store migration. It is
`kekmmdmdemecpbnmelolcnmcfmkpeilk`, and the file `extension-id.txt` records it.
Chrome derives it from the key: SHA-256 of the DER public key, first 16 bytes,
each nibble mapped to `a`–`p`. Because the id does not change, a pairing survives
replacing the folder — only a new token or a revoked one requires re-pairing.

The private half of that key pair is **not** in this repository, and is not
needed to load the unpacked extension. Losing it does not break installed
copies; it would only prevent a future store listing under the same id.

## Version handshake

Every request sends `X-Omera-Version`. The endpoint answers `426` with a
`min_extension_version` when this copy is too old, and both the toast and the
popup say so. Keep the manifest version at or above
`MIN_EXTENSION_VERSION` in `src-tauri/src/capture_server/policy.rs`;
`tests/extension-package.test.mjs` fails if the two drift.

## Packaging

```bash
node scripts/package-extension.mjs          # build into dist-extension/
node scripts/package-extension.mjs --check  # validate the tree only
node scripts/package-extension.mjs --upload # attach to the draft release
```

Output: `omera-capture.zip` (fixed name for the in-app link),
`omera-capture-<version>.zip`, and `omera-capture.zip.sha256`. Both archives
hold identical bytes. The archive root is the extension itself, so unzipping
produces a folder that **Load unpacked** accepts with no rearranging.
