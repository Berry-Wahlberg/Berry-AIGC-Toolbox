# Design system

The token layer: what exists, what it is called, how to consume it, and how to
change it without breaking the product.

Three files are generated, one is authored.

| File | Status | Role |
| --- | --- | --- |
| `design-tokens/colors.json` | **Authored** | Every colour, every contrast pair |
| `design-tokens/tokens.json` | Generated | Full system for tools and agents |
| `design-tokens/tokens.css` | Generated | `--om-*` custom properties, dark and light |
| `design-tokens/typography.json` | Generated | Type ramp, families, OpenType features |
| `design-tokens/desktop-bridge.css` | Generated | Maps the app's existing variables onto the tokens |

Generate all four with:

```bash
python scripts/build-tokens.py
```

Never edit a generated file. `scripts/validate.py` fails the build if a generated
file has drifted from its source.

---

## 1. Colour

### 1.1 Primitives

Raw values. Never referenced directly by a component; always through a semantic
token.

| Ramp | Steps |
| --- | --- |
| Graphite | 950 `#0B0B0E` · 900 `#0F0F13` · 850 `#141418` · 800 `#18181D` · 750 `#1E1E24` · 700 `#26262E` · 600 `#33333D` · 500 `#4A4A56` |
| Paper | 50 `#FFFFFF` · 100 `#FAFBFC` · 200 `#F0F2F5` · 300 `#E8EAEF` · 400 `#D5D9E0` |
| Ink | 900 `#101014` · 700 `#33333D` · 600 `#4B4B57` · 500 `#5F6070` |
| Cyan | 300 `#7FE3EF` · 400 `#35C9DC` · 500 `#12B5CB` · 600 `#0E97A9` · 700 `#0C6F7C` · 900 `#06323A` |
| Amber | 300 `#FFD979` · 400 `#FFC64A` · 500 `#FAB82B` · 600 `#D9990F` · 700 `#8A5F00` · 900 `#3A2900` |

### 1.2 Semantic — dark (default)

| Token | Value | CSS | Use |
| --- | --- | --- | --- |
| `bg.canvas` | `#0F0F13` | `--om-bg-canvas` | The grid well |
| `bg.panel` | `#18181D` | `--om-bg-panel` | Sidebar, inspector, toolbar |
| `bg.raised` | `#1E1E24` | `--om-bg-raised` | Cards, rows, popovers |
| `bg.hover` | `#26262E` | `--om-bg-hover` | Hover wash on a panel |
| `bg.inset` | `#0B0B0E` | `--om-bg-inset` | Recessed fields, code blocks |
| `line.rule` | `#26262E` | `--om-line-rule` | Hairline |
| `line.strong` | `#33333D` | `--om-line-strong` | Divider with weight |
| `line.focus` | `#12B5CB` | `--om-line-focus` | Focus ring |
| `text.primary` | `#F2F4F7` | `--om-text-primary` | Body |
| `text.secondary` | `#94A3B8` | `--om-text-secondary` | Labels, captions |
| `text.muted` | `#7C8899` | `--om-text-muted` | Metadata, placeholders |
| `text.disabled` | `#5A6474` | `--om-text-disabled` | Disabled — never body |
| `text.inverse` | `#101014` | `--om-text-inverse` | On cyan or amber fills |
| `signal.action` | `#12B5CB` | `--om-signal-action` | Primary action |
| `signal.action-hover` | `#35C9DC` | `--om-signal-action-hover` | Hover |
| `signal.action-press` | `#0E97A9` | `--om-signal-action-press` | Press |
| `signal.on-action` | `#101014` | `--om-signal-on-action` | Text on cyan |
| `signal.value` | `#D9990F` | `--om-signal-value` | Kept, saved, lit. Dark resolves to amber 600 so value sits level with action; 500 belongs to the mark |
| `signal.value-hover` | `#FAB82B` | `--om-signal-value-hover` | Hover |
| `signal.on-value` | `#101014` | `--om-signal-on-value` | Text on amber |
| `status.success` | `#3FB27F` | `--om-status-success` | Import complete |
| `status.warning` | `#C77E4F` | `--om-status-warning` | Missing file, partial metadata |
| `status.danger` | `#E5484D` | `--om-status-danger` | Destructive |
| `status.info` | `#6E9BD1` | `--om-status-info` | Neutral notice |

Light values live under `[data-om-theme="light"]` in `tokens.css`; the full table
is in `colors.json` → `semantic.light`.

### 1.3 Content hues

Eight hues for tags, avatars and chart series. Each has a text step for either ground:
`on-dark` for a 14% tint over a panel, `on-light` for paper.

| Name | Value | On dark | On light |
| --- | --- | --- | --- |
| cyan | `#12B5CB` | `#7FE3EF` | `#0C6F7C` |
| amber | `#FAB82B` | `#FFD979` | `#8A5F00` |
| sage | `#8FAE8B` | `#B7CFB4` | `#4C6648` |
| teal | `#4E9E9B` | `#8CCECA` | `#2C6664` |
| clay | `#B25F52` | `#DDAA9E` | `#6F362C` |
| slate | `#7C93B0` | `#BDCBDB` | `#42566F` |
| mauve | `#A98BB5` | `#D6C2DD` | `#654A70` |
| sand | `#C2A87E` | `#E5D3B4` | `#6B5535` |

### 1.4 Adding a colour

1. Add the primitive step to `colors.json` → `primitive`.
2. Add the semantic alias under `semantic.dark` **and** `semantic.light`.
3. Add every pair it participates in to `colors.json` → `pairs`.
4. Run `python scripts/build-tokens.py` and `python scripts/validate.py`.
5. A primitive with no semantic alias fails validation — unreferenced colour is
   how a palette rots.

---

## 2. Type

| Token | Size / line | Weight | Tracking | CSS prefix |
| --- | --- | --- | --- | --- |
| `display-1` | 56 / 58 | 600 | −0.03 em | `--om-fs-display-1` … |
| `display-2` | 40 / 44 | 600 | −0.025 em | |
| `title-1` | 28 / 34 | 600 | −0.02 em | |
| `title-2` | 22 / 28 | 600 | −0.015 em | |
| `title-3` | 18 / 24 | 600 | −0.01 em | |
| `body-1` | 15 / 24 | 400 | −0.005 em | |
| `body-reading` | 14 / 22 | 400 | 0 | |
| `body-2` | 13 / 20 | 400 | 0 | |
| `label` | 12 / 16 | 500 | +0.005 em | |
| `overline` | 11 / 14 | 600 | +0.08 em, uppercase | |
| `mono-body` | 13 / 20 | 400 | 0 | |
| `mono-ui` | 11 / 16 | 500 | +0.02 em | |
| `mono-prompt` | 13 / 22 | 400 | −0.01 em | |

Each step exposes four variables: `--om-fs-<step>`, `--om-lh-<step>`,
`--om-fw-<step>`, `--om-tracking-<step>`.

```css
.prompt-title {
  font-family: var(--om-font-sans);
  font-size: var(--om-fs-title-3);
  line-height: var(--om-lh-title-3);
  font-weight: var(--om-fw-title-3);
  letter-spacing: var(--om-tracking-title-3);
}

.metadata-value {
  font-family: var(--om-font-mono);
  font-size: var(--om-fs-mono-body);
  font-variant-numeric: tabular-nums;
}
```

Fonts are self-hosted. The repository ships `InterVariable.ttf` and
`JetBrainsMonoVariable.ttf`; web surfaces use WOFF2 subsets generated by
`scripts/build-fonts.py`. No CDN request is permitted — it would break the
offline claim (see `BRAND_AUDIT.md` §2.6).

---

## 3. Space, radius, motion

| Space | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| px | 0 | 2 | 4 | 6 | 8 | 12 | 16 | 20 | 24 | 32 | 40 | 48 | 64 | 80 |

| Radius | Value | Use |
| --- | --- | --- |
| `xs` | 2 | Chips, badge |
| `sm` | 4 | Thumbnails, inputs, buttons |
| `md` | 8 | Cards, menus |
| `lg` | 12 | Panels, dialogs |
| `xl` | 16 | Sheets |
| `full` | 999 | Pills, avatars |

| Motion | Value |
| --- | --- |
| `--om-dur-micro` | 90 ms |
| `--om-dur-base` | 140 ms |
| `--om-dur-overlay` | 220 ms |
| `--om-dur-exit` | 120 ms |
| `--om-ease-standard` | `cubic-bezier(0.2, 0.7, 0.2, 1)` |
| `--om-ease-enter` | `cubic-bezier(0.16, 1, 0.3, 1)` |

---

## 4. Layout tokens

| Token | Value | Note |
| --- | --- | --- |
| `--om-titlebar` | 48 px | Unchanged from the shipped app |
| `--om-sidebar` | 220 px | Unchanged |
| `--om-inspector` | 280 px | Unchanged |
| `--om-grid-gutter` | 12 px | |
| `--om-thumb-radius` | 4 px | |

---

## 5. The desktop bridge

`design-tokens/desktop-bridge.css` re-points the variables the application already
uses at the brand tokens. No component, template or script in the product changes.

```html
<link rel="stylesheet" href="style.css">
<link rel="stylesheet" href="design-tokens/desktop-bridge.css">
```

| App variable | Becomes |
| --- | --- |
| `--color-bg-app` | graphite 950 |
| `--color-bg-primary` | `bg.panel` |
| `--color-bg-secondary` | `bg.raised` |
| `--color-bg-tertiary` | `bg.hover` |
| `--color-text-primary/secondary/muted` | `text.*` |
| `--color-accent` | cyan 500 (default), cyan 700 (light), `#A9B2C0` (graphite) |
| `--color-warning` | `#C77E4F` (was `#F59E0B`) |
| `--border-color`, `--border-color-strong` | `line.rule`, `line.strong` |
| `--radius-sm/md/lg` | 4 / 8 / 12 |
| `--sidebar-width`, `--panel-width`, `--header-height` | 220 / 280 / 48 |

Legacy themes: `[data-theme="violet"]` resolves to the brand default. The violet
accent is retired (`BRAND_AUDIT.md` §4).

---

## 6. Naming rules

- CSS custom properties: `--om-<group>-<name>`, lowercase, hyphenated.
- Semantic before primitive: a component asks for `--om-signal-value`, never
  `--om-amber-500`.
- Tokens describe a role, not a colour: `value`, not `yellow`; `danger`, not `red`.
- Icons: `icon-<verb-or-noun>.svg`, one concept per file, ASCII only.
- No token may exist without a consumer. Validation reports orphans.

---

## 7. What is out of scope

- No component library is published from this repository. The bridge is the
  deliverable; the product keeps its own Vue components.
- No CSS framework, no utility classes, no theme builder.
- No new accent colours. Adding a fifth theme requires an approved decision record
  in `docs/BRAND_GUIDELINES.md` §7.
