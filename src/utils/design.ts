/** Omera layout tokens and small geometry helpers.
 *
 * The numbers live in src/design-tokens/tokens.css and ui-kit/layout.json in
 * the brand handover; this module is the typed mirror components read from.
 */
export const shell = {
  titlebar: 48,
  sidebar: 220,
  inspector: 280,
  gutter: 12,
  minWidth: 1120,
  minHeight: 720,
} as const;

/** Thumbnail grid: 168 px default, reflow inside 96–320 rather than resizing. */
export const grid = {
  thumbMin: 96,
  thumbDefault: 168,
  thumbMax: 320,
  gap: 12,
  padding: 12,
} as const;

/** Row heights. 28 px nav, 44 px toolbar, 26 px chip and field, 30 px
 * button, 22 px icon button, 18 px tag; these are spec numbers, not spacing
 * steps, so they stay explicit. */
export const rows = {
  nav: 28,
  toolbar: 44,
  chip: 26,
  field: 26,
  button: 30,
  iconButton: 22,
  tag: 18,
} as const;

/** Allowed radii. Any other value is a defect. */
export const radii = [2, 4, 8, 12, 16, 999] as const;

/** Motion durations in milliseconds, on one easing curve. */
export const durations = {
  micro: 90,
  base: 140,
  overlay: 220,
  exit: 120,
} as const;

export function clampThumb(value: number): number {
  if (!Number.isFinite(value)) return grid.thumbDefault;
  return Math.round(Math.min(grid.thumbMax, Math.max(grid.thumbMin, value)));
}
