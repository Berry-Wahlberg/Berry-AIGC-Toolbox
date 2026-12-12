# Reference to ComfyUI: send a captured or imported image as an input (M22, ships in 0.9.0 / 1.0.0)

Labels: `enhancement`, `area:ai`, `priority:p1`

Tracking: M22/M23 in [OMERA_1.0_MILESTONE_IMPACT.md](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).
Gap analysis: [OMERA_1.0_MILESTONE_IMPACT.md §5](https://github.com/BerryUIKI/Omera/blob/main/docs/OMERA_1.0_MILESTONE_IMPACT.md).

## Problem

The 1.0 positioning is "from reference to render, one library", and the fourth connective piece is a reference that can be sent straight to ComfyUI. Without it, 1.0 is import plus capture plus organizing — parity work — and the primary persona's strongest reason to switch is missing.

This is currently an unowned gap: the scope document lists it as a connective piece, and the workstream table has no line for it.

## Proposed outcome

A `Send to ComfyUI as input` action on a selected, imported or captured image that:

1. Uploads the image to the connected ComfyUI instance's input directory.
2. Injects it into the selected workflow as a `LoadImage` node or as a ControlNet reference image.
3. Reports endpoint errors in the UI rather than failing silently.

## Important correction

The earlier assessment said this "reuses the existing send-to-ComfyUI path". **It does not.** `send_to_comfyui` in `src-tauri/src/commands.rs` posts a workflow JSON to `{endpoint}/prompt`; there is no image-upload call anywhere in the repository, and no node-injection logic. This issue therefore includes a new upload path, even though the estimate is small.

## Design constraints

- Reuse the existing endpoint configuration (`comfyui_url`, default `http://127.0.0.1:8188`) and the existing local-endpoint validation used by completion indexing.
- Use ComfyUI's image upload endpoint, then reference the uploaded name from the workflow. Do not embed image bytes into the workflow JSON.
- Inject into a **named node** the user picks in a small dialog; do not guess a node. If the workflow has no `LoadImage` node, say so and stop.
- The reference image itself is read-only: sending it to ComfyUI must not move, copy within the library, or modify it.
- Failures — unreachable endpoint, rejected upload, node not found — surface as explicit error messages, not as a silent no-op.
- No new schema.

## Acceptance criteria

- [ ] A selected image can be sent to a running local ComfyUI as a `LoadImage` input, and the resulting node references the uploaded filename.
- [ ] The same action works as a ControlNet reference image when the workflow exposes a ControlNet loader node.
- [ ] With no `LoadImage` or ControlNet node present, the action explains why it cannot proceed and changes nothing.
- [ ] An unreachable endpoint produces an error message naming the endpoint; nothing is partially uploaded to the library.
- [ ] The reference image's bytes and mtime are unchanged after the action.
- [ ] One regression test against local protocol fixtures covers the upload and the injection.

## Scope and dependencies

- Depends on the capture endpoint only insofar as captured items become selectable; it works on any library image, so it can start before capture lands.
- Estimate: 1.0 engineer-week.
- If the calendar cannot absorb the week, cut folder tags from 1.0 rather than cutting this — the handoff is the differentiator, folder tags are parity.
