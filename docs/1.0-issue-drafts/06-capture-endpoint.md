# Loopback capture endpoint `/v1/capture` (M22, ships in 0.9.0)

Labels: `enhancement`, `area:security`, `priority:p1`

Tracking: M22 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).
Contract: [OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md §5.3](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md).

## Problem

The browser extension needs somewhere to send a captured image. Without a local endpoint there is no capture feature, and reference capture is one half of what makes 1.0 more than a gallery.

## Proposed outcome

An HTTP listener bound to `127.0.0.1` only, serving a versioned `/v1/capture` route that accepts either multipart bytes or a URL, writes the result into the managed vault, records provenance, and publishes the existing library-change event so the gallery refreshes without a restart.

## Security requirements

This is the first listening socket the application has ever opened. Treat it as a security boundary, not a convenience.

- **Bind `127.0.0.1` only.** No `0.0.0.0`, no LAN binding, no cloud relay.
- **Pairing token, per install.** Generated on first enable, shown once in Settings, revocable, with a last-used timestamp. Compare in constant time.
- **Token storage: the OS credential store.** The repository already has the mechanism — `src-tauri/src/config_store.rs` keeps secrets in the keyring and writes a `keyring:<uuid>` reference into `config.json`. A bearer token left in `config.json` would leak into configuration exports and cloud snapshot backups, so it must go through that path.
- **64 MiB cap**, enforced before and during the read, not only from `Content-Length`.
- **Content-type sniffing** from magic bytes; reject anything that is not an image or video container Omera can index.
- **SSRF guard** on the URL path: http/https only, resolve and reject loopback, link-local, private and multicast targets, no redirects to those ranges, bounded response size.
- **No client-supplied paths.** The filename is generated; the destination is a folder id validated against the database.
- **Writes only inside the managed vault**, never into a linked folder.
- **Origin check** for the extension is defense in depth, not the primary auth.
- **Version handshake**: the caller reports its version; the endpoint returns the minimum supported one so the toast and Settings can flag an outdated extension.
- **Default off.** The listener starts only when the user enables capture in Settings.

## macOS entitlement

The loopback listener will not bind under the App Sandbox without
`com.apple.security.network.server`. `src-tauri/Entitlements.plist` currently
grants only `files.user-selected.read-write` and `network.client`, and that file
is wired into `tauri.conf.json` → `bundle.macOS.entitlements`, so it applies to
the shipped DMG, not only the store build.

Add the entitlement in the same change, keep it behind the Settings toggle that
defaults to off, and verify the bind on the **notarized DMG**, not just a dev
build. Record the entitlement change in `docs/SIGNED_UPDATES.md` and in
`site/privacy.html` §4.

## Acceptance criteria

- [ ] The endpoint binds on `127.0.0.1` on Windows x64, macOS aarch64 and Linux x64, including the notarized macOS DMG.
- [ ] A request without a token, with a wrong token, or with a revoked token is rejected.
- [ ] A token rotated in Settings invalidates the old one immediately; the old token's last-used time remains visible.
- [ ] A request that exceeds 64 MiB is rejected without buffering the whole body.
- [ ] A file whose magic bytes disagree with its declared content type is rejected.
- [ ] The URL path refuses `http://127.0.0.1`, `http://[::1]`, `http://169.254.169.254`, `file://`, and a redirect into any of them.
- [ ] A capture lands in the library and the gallery refreshes without a restart.
- [ ] A duplicate content hash follows the same prompt path as clipboard ingest.
- [ ] Writing to a linked-folder destination id is refused.
- [ ] The token does not appear in `config.json` or in any exported backup.
- [ ] Unit and integration tests cover pairing, revocation, size, type, SSRF and duplicate paths.
- [ ] The installer stays inside `scripts/installer-budget.mjs` with `axum` + `tower` linked; if it does not, fall back to `tiny_http` rather than a hand-written parser.

## Scope and dependencies

- Choose `axum` + `tower` as the stack, with an installer-size gate before merge.
- Schema v21 adds the provenance columns; this endpoint is the writer.
- The extension issue is blocked on this contract being stable.
- Estimate: 2.5 engineer-weeks, excluding the extension.
