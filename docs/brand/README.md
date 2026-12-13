# Omera brand and design system

The identity that this repository implements, vendored from the 1.0.0 handover.
The documents below are the source of truth for the visual layer; the product
code follows them rather than re-deciding them.

## Where the rules live

| Document | Covers |
| --- | --- |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) | The token layer: colour, type, space, radius, motion, and how to change it |
| [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) | Type ramp, controls, spacing, states and the shell's composition |
| [VISUAL_IDENTITY.md](VISUAL_IDENTITY.md) | The mark, wordmark, lockups, app icon and the 24-glyph interface set |
| [IMAGERY.md](IMAGERY.md) | Screenshots, photography and illustration |
| [STATIONERY.md](STATIONERY.md) | Documents, decks and mail — not used by the app |
| [USAGE.md](USAGE.md) | What may be done with the name and the mark |
| [BRAND_GUIDELINES.md](BRAND_GUIDELINES.md) | Voice, tone and the decisions behind the identity |

Images referenced by the documents sit in [`assets/`](assets/); the product's own
copies of the marks live in `src/assets/brand/`.

## Where each piece lives in the product

| Handover asset | In this repository |
| --- | --- |
| `design-tokens/tokens.css` | `src/design-tokens/tokens.css` — the only file allowed literal hex |
| `design-tokens/colors.json`, `tokens.json`, `typography.json` | `src/design-tokens/` |
| `brand/fonts/*.woff2` | `src/assets/fonts/` — self-hosted, `font-display: swap` |
| `brand/logos/*.svg` | `src/assets/brand/`, rendered by `src/components/BrandMark.vue` |
| `brand/app-icons/` | `src-tauri/icons/`, `public/favicon-*.png`, `index.html` |
| `brand/icons/` | `src/utils/icons.ts` + `src/components/AppIcon.vue` |
| `ui-kit/layout.json` | `src/utils/design.ts` — the typed mirror components read |

The legacy variables (`--color-bg-*`, `--color-accent`, `--radius-*`,
`--transition-*`) are mapped onto the token layer in `src/style.css` so older
components keep working while they migrate. New code reads `--om-*` directly.

## Checks before review

The handover's eight checks apply to every UI change. Two are mechanical and run
in CI-adjacent tooling: literal colour (no hex outside `tokens.css`) and font
origin (no remote `@font-face`). The rest are review conditions:

1. Frame: 48 / 220 / 280 at default density; 168 px thumbnail.
2. Shape: radii from 2, 4, 8, 12, 16, 999; durations from 90, 140, 220, 120 ms.
3. Contrast: body 17.36:1, secondary 7.46:1, muted 5.32:1, action 7.74:1 on canvas.
4. Fill text: no white on a cyan or amber fill; those fills take ink text.
5. Mark sizes: mark not below 40 px, lockup not below 96 px, clear space honoured.
6. Focus: 2 px cyan 500 ring at 2 px offset, visible on canvas and on a selected row.

`tests/theme-contrast.test.mjs` asserts the token contract (contrast pairs, the
four themes, focus ring); the geometry numbers are mirrored in
`src/utils/design.ts`.
