# macOS `network.server` entitlement for the loopback capture listener (M22, ships in 0.9.0)

Labels: `bug`, `area:security`, `priority:p1`

Tracking: M22 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).
Plan: [OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md §5.4](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_SCOPE_AND_RELEASE_PLAN.md).

## Problem

The capture endpoint will silently fail to bind on macOS as shipped.

`src-tauri/Entitlements.plist` enables `com.apple.security.app-sandbox` and
grants only:

- `com.apple.security.files.user-selected.read-write`
- `com.apple.security.network.client`

That file is referenced from `tauri.conf.json` → `bundle.macOS.entitlements`, so
it applies to the **notarized DMG that most macOS users install**, not only to
the Mac App Store build. A process under the App Sandbox cannot accept inbound
connections — including on loopback — without
`com.apple.security.network.server`. The endpoint would work in a dev build and
fail in the release artifact, which is the worst possible place to find out.

This was missing from the first 1.0 plan. It is called out here so the endpoint
work does not ship into a release that cannot capture on macOS.

## Proposed outcome

Add `com.apple.security.network.server` with the capture feature, gated so it is
only exercised when the user enables the listener.

## Requirements

- Add the entitlement in the same change as the endpoint, not before and not
  after.
- Keep the listener **default off**, controlled by a `Settings → Capture`
  toggle. A user who never enables capture never has a listening socket.
- Keep the bind on `127.0.0.1`. The entitlement permits a listener; the code
  must still refuse any non-loopback address.
- Record the entitlement in `docs/SIGNED_UPDATES.md` as part of the 0.9.0
  receipt.
- Update `site/privacy.html` §4 (macOS App Sandbox & Permissions) to name the
  three entitlements and explain that `network.server` opens no port to the LAN
  or the internet.
- Confirm the Mac App Store build (`mas-release.yml`) and the DMG build
  (`release.yml`) both sign with the updated entitlements file; they already
  reference the same path, but the 0.9.0 receipt should show it.

## Acceptance criteria

- [ ] A notarized DMG build of 0.9.0 can bind the capture listener when the toggle is on.
- [ ] With the toggle off, no socket is listening and `/v1/capture` is unreachable.
- [ ] The listener refuses to bind any address other than `127.0.0.1`.
- [ ] The entitlement list in `site/privacy.html` matches `Entitlements.plist` exactly.
- [ ] The 0.9.0 receipt in `docs/SIGNED_UPDATES.md` records the entitlement change.
- [ ] Gatekeeper accepts the notarized, stapled DMG built with the new entitlement.

## Scope and dependencies

Depends on the capture endpoint issue. This is the smallest issue in the 1.0 set and blocks a release artifact, so it should not be deferred to qualification.
