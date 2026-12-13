# Visual identity

The mark, the wordmark, the lockups, the icon, and the rules that keep them
recognisable at every size the product actually uses.

![Omera primary lockup](assets/logos/omera-primary.svg)

---

## 1. The mark

Four frames in a 2×2 field. The top-right frame is lit.

![Omera mark](assets/logos/omera-mark.svg)

### 1.1 What it means

- **Three frames** are the library: pictures waiting to be found.
- **The light** is the one you kept, the one with the prompt you can still read.
- The gap between the frames is the only negative space in the mark. It is what
  keeps four blocks reading as four, not one.

The story is the strategic idea from `BRAND_STRATEGY.md` §5, drawn once:
*three frames and a light.*

### 1.2 Construction

Built on a 1024 grid. All values are exact and reproducible from
`scripts/omera_geometry.py`.

| Property | Standard | Compact |
| --- | --- | --- |
| Field (bounding box) | 640 | 704 |
| Cell | 288 | 288 |
| Gap between cells | 64 (10.0% of field) | 128 (18.2%) |
| Cell radius | 44 (15.3% of cell) | 64 (22.2%) |
| Cell offset from centre | 176 | 208 |
| Lit cell | top-right | top-right |

Two variants exist for one reason: at 16–32 px the standard gap rasterises to
1.6–3.2 px and the cells begin to merge. The compact variant widens the gap and
the corner radius so the mark still reads as four cells at 16 px.

**Switch at 40 px.** Below 40 px use `omera-mark-compact.svg`; at and above,
use `omera-mark.svg`.

### 1.3 Why not the old icon

The previous icon was two gradient forms with a Gaussian glow and a satellite
dot. At 1024 px it was attractive. It failed in three places the brand actually
lives:

| Failure | Consequence |
| --- | --- |
| Glow depends on a filter | Most icon pipelines and every favicon rasteriser either drop or muddy it |
| Satellite dot is ~4% of the field | Gone below 32 px |
| Two gradients + a light | Reads as "AI magic", the register the product deliberately avoids |

The new mark has no gradient, no filter, no sub-element smaller than 12% of the
field. It is four rounded rectangles. That is the point.

### 1.4 Optical corrections

- The lit cell is **not** brighter in size; all four cells are identical. A larger
  amber cell would tilt the mark and read as a notification badge.
- At 16 px the lit cell keeps full saturation. Desaturating it for balance makes
  the amber look like a dirty white.
- The mark is never rotated. A tilted grid reads as a diamond, and a diamond reads
  as a tag.

---

## 2. The wordmark

**omera** — lowercase, Inter, weight 600, optical size 32, tracking −0.02 em,
outlined and committed as SVG paths.

![Omera wordmark](assets/logos/omera-wordmark.svg)

| Metric | Value |
| --- | --- |
| Units per em | 2048 |
| x-height | 1056 (51.6% of em) |
| Advance width | 5752 units (2.81 em) |
| Ink width | 5578 units (2.72 em) |
| Source | `brand/fonts/InterVariable.ttf`, instanced at `wght 600, opsz 32` |
| Outlines | `brand/logos/source/omera-wordmark.json` + `.svg` |
| Licence | SIL OFL 1.1 — outlining is permitted, attribution in `licences/` |

Lowercase is deliberate. A capital O at the same weight makes the lockup
top-heavy against a square mark, and the lowercase `o` echoes the rounded cell.

**Never retype the wordmark.** It is drawn, not set: the tracking, the `r`
terminal, and the `a` bowl are fixed in the outlines. Setting "omera" in Inter at
a random tracking produces a near-miss that reads as a mistake at large sizes.

---

## 3. Lockups

### 3.1 Primary — horizontal, baseline aligned

![Primary lockup on light](assets/logos/omera-primary.svg)
![Primary lockup on dark](assets/logos/omera-primary-on-dark.svg)

| Relationship | Value |
| --- | --- |
| Mark height | 1.44 × wordmark x-height |
| Gap, mark to wordmark | 0.40 × wordmark x-height |
| Alignment | Mark baseline = wordmark baseline |
| Total width | 3.67 × wordmark size |
| Total height | 0.78 × wordmark size |

The mark sits on the same baseline as the text, not centred against it. Centring
is what makes a lockup look assembled rather than drawn.

### 3.2 Stacked — for square and narrow placements

![Stacked lockup](assets/logos/omera-stacked.svg)

| Relationship | Value |
| --- | --- |
| Mark height | 1.62 × wordmark x-height |
| Gap | 0.42 × wordmark x-height |
| Alignment | Both centred on the same axis |

Use stacked only when the horizontal lockup would fall below its minimum width.
It is not an alternative style.

### 3.3 Clear space

![Clear space](assets/logos/omera-clear-space.svg)

Clear space is **0.25 × the mark height** on all four sides, measured from the
mark's bounding box. Nothing enters it: no text, no rule, no edge of a card.

### 3.4 Minimum sizes

| Asset | Digital minimum | Print minimum |
| --- | --- | --- |
| Mark | 16 px (compact), 40 px (standard) | 6 mm |
| Horizontal lockup | 96 px wide | 28 mm wide |
| Stacked lockup | 64 px wide | 20 mm wide |
| App icon | 16 px | 6 mm |

Below these sizes the wordmark's stems fall under one device pixel.

---

## 4. Colour in the identity

| Role | Colour | Where |
| --- | --- | --- |
| Structure | Graphite 950–700, Paper 50–400 | Surfaces, rules, text |
| Action | Cyan 500 `#12B5CB` | Primary buttons, links, focus, selection |
| Value | Amber 500 `#FAB82B` in the mark; 600 `#D9990F` in the interface | The lit cell, saved state, "kept" marks |
| Status | Success / ochre / danger / info | Only ever as a status |
| Content | 8 tag hues | Tags, avatars, chart series |

Full values, contrast pairs and usage rules: `design-tokens/colors.json` and
`docs/DESIGN_LANGUAGE.md` §2.

**The rule that matters:** cyan is what you *do*, amber is what you *keep*.
Amber is never a warning, and cyan is never a decoration.

---

## 5. The app icon

![App icon](assets/logos/omera-app-icon.svg)

| Property | Value |
| --- | --- |
| Canvas | 1024 × 1024 |
| Tile | Graphite 800 `#18181D`, full bleed |
| Corner radius | 232 (22.66% of canvas) |
| Mark scale | 1.14 × field — the mark occupies 71.3% of the canvas |
| Mark inset | 147 px on each side |
| Small-size variant | Compact mark at 16–32 px |

The tile is a panel, not a picture: the icon is a lit window in a dark shell,
which is exactly what the application is. It has no border, no gloss, no shadow
and no gradient. On macOS the system mask supersedes the radius; on Windows the
`.ico` carries the rounded tile.

**Platform files:** `brand/app-icons/` — 12 PNG sizes, a 7-size `.ico`, opaque
180/192/512 for iOS and Android, and 16/32/48 favicons.

---

## 6. The interface icon set

![Icon set](assets/icons/omera-icons-overview.svg)

24 px grid · 1.75 px stroke · round caps and joins · `currentColor` ·
3 px optical margin.

24 icons ship in `brand/icons/`. The language is inherited from the product's own
`AppIcon.vue`, which already used these numbers — this system formalises it rather
than replacing it.

**Reserved motif.** The 2×2 grid belongs to the mark. The interface does not use a
2×2 grid icon for "grid view"; it uses the masonry `gallery` glyph instead. When a
product's logo is a common UI symbol, the UI yields.

Sizes: 16, 20, 24, 32. Stroke weight does not change with size — a 1.5 px stroke at
16 px reads lighter than the mark next to it.

---

## 7. Motion

| Token | Value | Use |
| --- | --- | --- |
| `micro` | 90 ms | Hover, press, checkbox |
| `base` | 140 ms | Menus, panel resize, tab change |
| `overlay` | 220 ms | Dialogs, command palette |
| `exit` | 120 ms | Anything leaving |

Easing: `cubic-bezier(0.2, 0.7, 0.2, 1)` for movement,
`cubic-bezier(0.16, 1, 0.3, 1)` for entrances.

Two identity-level rules:

1. **One thing lights at a time.** A hover lights a cell; a selection lights a
   cell; a dialog lights the room. Never two simultaneous accent animations.
2. **Nothing scales.** Thumbnails change layout, not size. A scaling thumbnail
   makes the library feel like a slideshow.

---

## 8. Imagery

There is no photography, no illustration and no abstract render in this identity.

The imagery is the product: screenshots of a real library, cropped to a window,
framed by a 1 px hairline, never tilted, never placed on a gradient, never given a
drop shadow. If a surface needs a picture, it shows the pictures the user made.

This is a deliberate constraint. A library brand that illustrates itself with
invented artwork is advertising someone else's work.
