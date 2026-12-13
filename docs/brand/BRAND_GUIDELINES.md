# Brand guidelines

The operational manual: which file to use, where, and what not to do. Read this
before producing anything with the Omera name on it.

---

## 1. Choose the asset

| Situation | Asset |
| --- | --- |
| Website header, README top, slide cover | `omera-primary.svg` (light) or `omera-primary-on-dark.svg` (dark ground) |
| Square placement, avatar, app store tile | `omera-stacked.svg` |
| Editorial, footer, "made with" credit | `omera-wordmark.svg` |
| 16–32 px anywhere | `omera-mark-compact.svg` |
| 40 px and above, no wordmark | `omera-mark.svg` |
| Single-colour print, embroidery, laser | `omera-mark-mono.svg` or `omera-mark-white.svg` |
| Favicon, tab, bookmark | `brand/app-icons/favicon-16.png`, `-32.png`, `favicon.ico` |
| Desktop, store, dock | `brand/app-icons/omera-1024.png`, `.ico`, `-180-ios.png` |
| Social preview card | `applications/social-media/` (1200 × 630) |
| Documents, decks | `brand/logos/png/*@2x.png` |

One rule that overrides the table: **if the asset has to be recoloured to work,
the placement is wrong.** Use the on-dark variant, do not apply a filter.

---

## 2. Minimum sizes and clear space

| Asset | Digital | Print |
| --- | --- | --- |
| Mark (compact) | 16 px | 6 mm |
| Mark (standard) | 40 px | 10 mm |
| Horizontal lockup | 96 px wide | 28 mm |
| Stacked lockup | 64 px wide | 20 mm |

Clear space: **0.25 × mark height** on all sides. Nothing crosses it — not a rule,
not a caption, not the edge of a card.

---

## 3. Surfaces

### 3.1 Website

- Ground: `graphite.950`. Content panels: `graphite.800`.
- Headline: `display-2` on desktop, `title-1` on mobile.
- One cyan call to action above the fold. Amber may appear once, marking a kept
  picture in a screenshot.
- Screenshots are the hero imagery: real windows, 1 px hairline, no tilt, no glow.
- Fonts are local WOFF2 subsets served from the site. No Google Fonts, no CDN.
- Open Graph and Twitter cards use a 1200 × 630 PNG, never an SVG.

### 3.2 Desktop application

- The bridge file is the only required change; see `docs/DESIGN_SYSTEM.md` §5.
- Title bar: app icon at 16 px, wordmark not used below 48 px height.
- Never place the logo inside the thumbnail grid.

### 3.3 GitHub

- Repository avatar: `omera-1024.png`.
- Social preview: `applications/github/social-preview.png` (1280 × 640).
- README: horizontal lockup at 320–420 px, never larger than the first heading.
- Badges follow `flat-square` with brand neutrals; no coloured shields.

### 3.4 Social

- 1200 × 630 for link cards; 1080 × 1080 for square posts.
- The mark may be cropped at the edge on square posts; the wordmark may not.
- No text over photography. There is no photography (see `VISUAL_IDENTITY.md` §8).

### 3.5 Documents and decks

- Cover: mark at 64 px, title in `display-2`, proof line in `mono-ui`.
- Body: `body-reading`, 1.6 line height, 24 mm margins.
- Section labels: `overline`, uppercase, +0.08 em.
- Page footer: `Local-first · Lossless metadata · Apache-2.0.` in `mono-ui` at 40%
  opacity.

### 3.6 Print

- Mono mark for one-colour work; two-colour work uses cyan 500 + amber 500.
- Minimum 6 mm; below that, print the wordmark only.
- Paper stock: uncoated, warm white. The brand has no dark print variant — a
  graphite flood at small sizes fills in.

### 3.7 Co-branding and third-party use

- The Omera mark sits first, separated by a 1 px vertical rule at 24 px height.
- Equal height, never equal width.
- No lockup with another mark that implies endorsement. Omera is Apache-2.0
  software; forks may state "based on Omera" in text but may not use the mark as
  their own icon.

---

## 4. Do not

| Never | Why |
| --- | --- |
| Recolour the mark outside cyan, amber, ink, paper | The two accents *are* the system |
| Rotate, skew, outline, or add a shadow | The mark is a grid; a tilt reads as a tag |
| Place the mark on a photograph | No photography exists in the identity |
| Rebuild the mark from four CSS squares | Radius and gap are optical, not arithmetic |
| Retype the wordmark | It is drawn; see `VISUAL_IDENTITY.md` §2 |
| Put the logo inside an app screenshot | It competes with the interface |
| Use amber for warnings or errors | Amber means kept |
| Use cyan for charts or tags | Cyan means action |
| Set a headline in monospace | Mono is for facts |
| Add a gradient to any surface | The identity is flat |

---

## 5. Voice, in one screen

| Do | Do not |
| --- | --- |
| Name the number: "4.48 s for 1,000 images" | "Blazing fast" |
| Name the tool: "ComfyUI, Automatic1111" | "All popular tools" |
| One sentence, one job | Semicolon chains in headlines |
| Dry understatement | Exclamation marks, emoji |
| "Your files stay where they are." | "Your files are safe with us!" |

Capitalisation: **Omera** in prose, **omera** in the wordmark. Never OMERA.

---

## 6. Localisation

- Seven locales ship: en, zh-CN, zh-TW, ja, de, fr, es.
- No letter-spacing on CJK; `overline` tracking is Latin-only.
- No uppercase transforms on translatable strings.
- CJK line height 1.7; Latin 1.5–1.6.
- Buttons size to content; German runs ~30% longer than English.
- The tagline is translated, not transliterated. Current approved forms live in
  `design-tokens/brand.json` → `locales`.

---

## 7. Changing the brand

A change to the mark, the accent colours, the wordmark or the typeface requires a
decision record. Add it to this section with:

1. **The rule being changed**, quoted.
2. **The evidence** that the current rule fails — a rendering, a measurement, a
   contrast ratio, a support thread.
3. **The replacement**, with the same artefact regenerated by script.
4. **The migration**: which assets change, which users notice, which release.

Changes that do not need a record: adding an icon, adding a content hue, fixing a
typo, adding a surface mock-up.

### 7.1 Records

| # | Date | Decision |
| --- | --- | --- |
| D-1 | 2026-12 | Retire indigo `#6366F1` and violet `#A855F7`; cyan is the only action colour. |
| D-2 | 2026-12 | Warning moves from `#F59E0B` to ochre `#C77E4F` to free hue 41° for value. |
| D-3 | 2026-12 | Mark replaced: four frames and a light. The two-gradient icon is retired. |
| D-4 | 2026-12 | Wordmark set in Inter SemiBold, outlined, not a drawn typeface. |
| D-5 | 2026-12 | Trunk-based `main`; no long-lived `dev` branch (matches the product's `BRANCH_POLICY.md` v4.0). |
| D-6 | 2026-12 | Content hue clay moves from `#C97F63` to `#B25F52`; ochre belongs to warning alone. |
| D-7 | 2026-12 | `signal.value` resolves to amber 600 in the interface; amber 500 is the mark's lit cell only. |
| D-8 | 2026-12 | Content hues gain a measured `on-dark` text step instead of borrowing the mid step. |

**D-6 · Clay moved out of the warning's hue.**

- *Rule:* the colour discipline says amber never carries a warning. The same logic
  applies one level down: no content hue may sit on the warning's hue, or a tag chip
  and an alarm become the same colour.
- *Evidence:* measured in OKLab, `clay #C97F63` was 2.4 ΔE from `status.warning
  #C77E4F` — close enough to be the same colour on a screen. Sand is 10.3 away and
  mauve 8.8, so clay was the only true duplicate.
- *Replacement:* `#B25F52`, on-light `#6F362C`. That is 9.1 ΔE from the warning, 18.5
  from sand, 15.0 from mauve, and 9.38:1 as text on paper.
- *Migration:* `design-tokens/colors.json` is the source; `tokens.css`, `tokens.json`,
  the design system table and the desktop mock-up follow. No shipping product uses
  content hues yet, so no user-visible change lands with it.

**D-7 · Amber has two steps by design.**

- *Rule:* "Amber is what the user keeps" and "the interface has one action colour,
  cyan" imply amber must read as a value mark, never as a competing action.
- *Evidence:* with `signal.value` at amber 500 `#FAB82B`, a starred tile measured
  10.89:1 on the canvas against the selection ring's 7.74:1 — the star shouted louder
  than the thing the user was pointing at. At amber 600 `#D9990F` the same pair is
  7.17:1, within 0.03 of cyan, and the ring is read first again.
- *Replacement:* `signal.value` `#D9990F`, `value-hover` `#FAB82B`. Amber 500 stays in
  the palette for the mark's lit cell and for campaign artwork at poster scale, where
  there is no ring to compete with.
- *Migration:* one token, one CSS custom property, and every surface that used
  `--om-amber-500` as ink. The logo does not change: it was already marketing 500.

**D-8 · Content hues carry their own text step.**

- *Rule:* a tag chip is a text pair, so it meets 4.5:1 on its own 14% tint.
- *Evidence:* clay at the mid step measured 4.16:1 on the dark chip tint, and sage
  3.9:1 — both under the floor at 11 px. The mid steps were tuned against the canvas,
  not against the tint they sit on.
- *Replacement:* a measured `on-dark` step per hue — cyan `#7FE3EF`, amber `#FFD979`,
  sage `#B7CFB4`, teal `#8CCECA`, clay `#DDAA9E`, slate `#BDCBDB`, mauve `#D6C2DD`,
  sand `#E5D3B4`. Measured on the 14% tint they run 7.53–9.79:1. Eight new `pairs`
  entries lock the floor in the validator.
- *Migration:* `build-tokens.py` emits `--om-content-<name>-on-dark`; chips use it;
  the light theme keeps the mid step as ink, which already passes on paper.

---

## 8. Legal

- **Code and assets** in this repository are Apache-2.0, matching the product.
- **Fonts** are SIL OFL 1.1; texts in `licences/`. Outlining the wordmark is
  permitted; redistributing the fonts requires the licence to travel with them.
- **The mark is not a trademark registration.** No claim of registered status is
  made anywhere in this repository. Using the name "Omera" for a fork is
  permitted by the licence; using the mark as the fork's icon is not.
- **No endorsement claim.** "Works with ComfyUI" describes a file format reader,
  not a partnership. Never imply affiliation with any generator.
