# Design language

How Omera looks and behaves as an interface: surfaces, colour roles, density,
components, and the ten rules that decide arguments.

---

## 1. The room

Omera is drawn as a room with four depths. Every surface in the product is one of
them; no component invents a fifth.

| Layer | Token | Value | What lives here |
| --- | --- | --- | --- |
| Frame | `graphite.950` | `#0B0B0E` | Window ground, title bar, the edge of the app |
| Furniture | `bg.panel` | `#18181D` | Sidebar, inspector, toolbar, menus |
| Objects | `bg.raised` | `#1E1E24` | Cards, list rows, popovers sitting on a panel |
| Well | `bg.canvas` | `#0F0F13` | The thumbnail grid — recessed, so pictures sit *in* it |

The well is darker than the panels on purpose. A grid floating on the same value
as its toolbar reads as one undifferentiated sheet; a recessed well makes every
thumbnail a physical thing lying in a drawer.

There are no drop shadows on panels. Depth is a hairline plus a value step. The
only shadows in the system are on menus and dialogs, because those genuinely
float above the room.

---

## 2. Colour roles

| Role | Token | Dark | Light | Never used for |
| --- | --- | --- | --- | --- |
| Action | `signal.action` | `#12B5CB` | `#0C6F7C` | Decoration, charts, badges |
| Value | `signal.value` | `#D9990F` | `#8A5F00` | Warnings, alerts, errors |
| Success | `status.success` | `#3FB27F` | `#22694C` | "Saved" — saved is amber |
| Warning | `status.warning` | `#C77E4F` | `#7A4A2C` | Anything about keeping a file |
| Danger | `status.danger` | `#E5484D` | `#8E2226` | Deletion confirmation copy |
| Info | `status.info` | `#6E9BD1` | `#3B5C84` | Links |
| Content | `content.*` | 8 hues | 8 dark variants | Chrome, buttons, focus |

### 2.1 The three-colour law

1. **Cyan is what you do.** Primary buttons, links, focus rings, active tab.
2. **Amber is what you keep.** Star, saved, "in library", the lit cell.
3. **Neutrals are everything else.** Ninety percent of the interface is graphite
   and paper.

A screen with two cyan elements and no amber is normal. A screen with amber on
anything the user has not chosen is a bug.

Amber has two steps by design. The interface resolves `signal.value` to 600
(`#D9990F`, 7.17:1 on a panel), which puts it level with cyan so the selection ring
is seen first; 500 (`#FAB82B`) is the mark's lit cell and stops there.

### 2.2 Contrast, measured

Every pair below is computed from the tokens with the WCAG 2.1 formula and is
re-checked by `scripts/validate.py` on every pull request.

| Pair | Ratio | Verdict |
| --- | --- | --- |
| `text.primary` on `bg.canvas` | 17.36 | AAA |
| `text.secondary` on `bg.canvas` | 7.46 | AAA |
| `text.muted` on `bg.canvas` | 5.32 | AA |
| `text.disabled` on `bg.canvas` | 3.20 | Non-text only |
| cyan 500 on `bg.canvas` | 7.74 | AAA for text |
| amber 500 on `bg.canvas` (mark only) | 10.89 | AAA |
| amber 600 on `bg.panel` (interface) | 7.17 | AAA |
| cyan 700 on paper 200 | 5.23 | AA |
| amber 700 on paper 200 | 5.04 | AA |
| ink 900 on paper 200 | 16.93 | AAA |
| **paper on cyan 500** | **2.20** | **Fail — fill only with ink text** |

The last row is the one that gets violated. A cyan button with white text is the
default in most systems and it fails here. Cyan fills take `ink.900` text
(7.68:1). Amber fills take ink too (10.81:1).

---

## 3. Density

| Measure | Value | Note |
| --- | --- | --- |
| Row height | 32 px | One line of `body-2` plus 6 px above and below |
| Control height | 32 px | Buttons, inputs, selects, tabs |
| Icon size in controls | 16 px | 24 px only in the title bar and empty states |
| Grid gutter | 12 px | Between thumbnails, both axes |
| Thumbnail | 96–320 px, default 168 | User-resizable; the grid reflows, the gutter does not change |
| Panel padding | 16 px | Never 12; 24 only in dialogs |
| Section rhythm | 24 px | Between inspector sections |

The product's shell numbers are unchanged from the shipped app: 220 px sidebar,
280 px inspector, 48 px title bar.

---

## 4. Typography in the interface

| Use | Token | Size / line | Weight |
| --- | --- | --- | --- |
| Default text | `body-1` | 15 / 24 | 400 |
| Inspector prose, settings help | `body-reading` | 14 / 22 | 400 |
| Dense rows, table cells | `body-2` | 13 / 20 | 400 |
| Buttons, tabs, field labels | `label` | 12 / 16 | 500 |
| Section labels | `overline` | 11 / 14, +0.08 em, uppercase | 600 |
| Paths, dimensions, seeds, model names | `mono-body` | 13 / 20 | 400 |
| Badges, counters, shortcuts | `mono-ui` | 11 / 16, +0.02 em | 500 |
| Prompt editor | `mono-prompt` | 13 / 22 | 400 |

**Uppercase appears once**: in `overline`, always at 11 px with +0.08 em tracking.
There is no other uppercase in the product. No small caps, no all-caps buttons.

Numbers in metadata always use `font-variant-numeric: tabular-nums` so a column of
file sizes does not wobble.

---

## 5. Components

### 5.1 Button

| Size | Height | Padding | Type |
| --- | --- | --- | --- |
| Default | 32 | 0 12 | `label` 12/16 500 |
| Compact | 24 | 0 8 | `label` 12/16 500 |
| Icon only | 32 × 32 | — | 16 px icon, centred |

| Variant | Fill | Text | Border |
| --- | --- | --- | --- |
| Primary | cyan 500 | ink 900 | none |
| Secondary | `bg.raised` | `text.primary` | 1 px `line.rule` |
| Ghost | transparent | `text.secondary` | none |
| Danger | danger | paper 50 | none |

Radius 4. No gradient, no shadow, no uppercase. Hover changes value by one step,
not by adding a glow.

### 5.2 Input

Height 32, radius 4, fill `bg.raised`, 1 px `line.rule`; focus adds a 2 px cyan
ring at 2 px offset and does **not** change the border colour (a border that
changes width shifts the text by a pixel).

### 5.3 Thumbnail

- Radius 4, 1 px hairline at `rgba(255,255,255,0.06)`.
- The image is `object-fit: cover`, never letterboxed.
- Hover: hairline becomes cyan at 40%, filename and dimensions fade in over
  90 ms. The image itself does not move or scale.
- Selected: 2 px cyan ring, offset 2, plus a 12% cyan wash over the caption area.
- Missing file: the tile keeps its size, shows a dashed hairline and the mono
  label `missing`.

### 5.4 Badge

Height 20, radius 2, padding 0 6, `mono-ui` 11/16. Backgrounds are one of the
eight content hues at 14% opacity with the same hue at full strength for text.
Badges never use cyan or amber — those are reserved for action and value.

### 5.5 Menu

Width 240 (min), item height 32, radius 8, shadow `menu`, 1 px top highlight.
Shortcuts are right-aligned in `mono-ui`. Destructive items sit last, separated by
a hairline, in danger.

### 5.6 Dialog

Radius 12, shadow `dialog`, max width 560, padding 24. Title `title-2`. Actions
right-aligned, primary last. The dialog is the only place a 24 px padding is
allowed.

### 5.7 Toast

Bottom-right, 320 wide, radius 8, `bg.raised`, 1 px hairline, 4 px left edge in
the status colour it represents. Auto-dismiss 4 s; never stacks more than three.

### 5.8 Empty state

One 24 px icon at 40% opacity, one `title-3` line, one `body-2` line, one
secondary button. No illustration. The empty state of a library is a fact, not an
opportunity for mascots.

---

## 6. Focus and selection

- Focus ring: 2 px cyan, 2 px offset, `border-radius` inherited. Visible on every
  interactive element, including thumbnails and menu items.
- Never remove the outline without replacing it.
- Selection and focus are different states and must look different: selection is
  a filled ring on the object, focus is an outer ring around it.

---

## 7. Motion

90 ms micro, 140 ms base, 220 ms overlay, 120 ms exit. Full table in
`design-tokens/tokens.json` → `motion`.

- Hover and press: opacity and value only.
- Panel resize: no animation while dragging; 140 ms spring-free settle on release.
- Dialog: 8 px rise plus opacity, 220 ms. Exit 120 ms, no rise.
- Nothing loops. No skeleton shimmer; a loading tile is a flat `bg.raised`
  rectangle with a 1 px hairline.

`prefers-reduced-motion` replaces all movement with a 90 ms opacity change.

---

## 8. Accessibility floor

| Requirement | Value |
| --- | --- |
| Text contrast | 4.5:1 minimum, 7:1 for body copy |
| Non-text contrast (borders, icons) | 3:1 |
| Pointer target | 32 × 32 minimum |
| Keyboard | Every action reachable; no drag-only operation |
| Focus visible | Always, 2 px cyan at 2 px offset |
| Motion | Respects `prefers-reduced-motion` |
| Zoom | Layout holds at 200% |
| Language | 7 locales; `lang` set per string group |

### 8.1 Localisation rules

- No letter-spacing on CJK. `overline`'s +0.08 em is Latin-only; zh-CN, zh-TW and
  ja override it to 0.
- No `text-transform: uppercase` on any string that will be translated.
- Buttons size to content; German and French run 30% longer than English.
- Line height for CJK is 1.7, not 1.5.

---

## 9. Ten rules

1. **The picture is the interface.** Chrome recedes; the grid is the content.
2. **Hairline, not shadow.** Except menus and dialogs, which float.
3. **Cyan acts, amber keeps.** Nothing else is allowed to mean either.
4. **One accent moment per screen.** If two things compete, one is decoration.
5. **32 px rows.** Density is a feature of a file manager.
6. **Mono for facts.** Paths, seeds, dimensions, hashes. Never for prose.
7. **Never scale a thumbnail on hover.** Move the container, not the picture.
8. **No uppercase except section labels.**
9. **Numbers are tabular.** Always.
10. **If it needs a tooltip to be understood, the label is wrong.**
