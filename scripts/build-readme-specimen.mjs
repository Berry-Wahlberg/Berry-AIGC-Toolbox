#!/usr/bin/env node
/**
 * Build the README app specimens.
 *
 * The site and the store show photographs of the running app (a Chrome capture,
 * scripts/capture-site-shots.mjs). The README shows a specimen instead: the same
 * window, hand-authored as SVG from the shipped tokens, because 40 KB beats
 * 1.7 MB and stays sharp at any zoom. Nothing here is traced from a bitmap and
 * nothing is invented: the geometry comes from src/design-tokens/tokens.css
 * (220 / 48 / 280 shell, 12 px gutter, 8 px card radius) and the copy is the
 * fictional sample data docs/brand/IMAGERY.md §6 asks for.
 *
 *   node scripts/build-readme-specimen.mjs
 *
 * Writes docs/screenshots/{studio,models}_{dark,light}.svg. Node only, no deps.
 */
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const WIDTH = 1440;
const HEIGHT = 900;
const TITLEBAR = 48;
const SIDEBAR = 220;
const INSPECTOR = 280;
const STATUS = 24;
const GALLERY_X = SIDEBAR;
const GALLERY_W = WIDTH - SIDEBAR - INSPECTOR;
const GALLERY_BOTTOM = HEIGHT - STATUS;

const SANS = "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif";
const MONO = "'JetBrains Mono', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

/* src/design-tokens/tokens.css, both themes. */
const themes = {
  dark: {
    canvas: "#0B0B0E",
    panel: "#18181D",
    raised: "#1E1E24",
    hover: "#26262E",
    inset: "#0B0B0E",
    rule: "#26262E",
    strong: "#33333D",
    text: "#F2F4F7",
    text2: "#94A3B8",
    muted: "#7C8899",
    action: "#12B5CB",
    onAction: "#101014",
    value: "#D9990F",
    onValue: "#101014",
    success: "#3FB27F",
    /* content-*-on-dark: thumbnails are drawn from the palette, not from files. */
    art: ["#B7CFB4", "#8CCECA", "#DDAA9E", "#BDCBDB", "#D6C2DD", "#E5D3B4"],
    artGround: "#18181D",
    scrim: "rgba(11,11,14,.62)",
    shadow: "#0B0B0E",
  },
  light: {
    canvas: "#F0F2F5",
    panel: "#FFFFFF",
    raised: "#FAFBFC",
    hover: "#E8EAEF",
    inset: "#FAFBFC",
    rule: "#E8EAEF",
    strong: "#D5D9E0",
    text: "#101014",
    text2: "#4B4B57",
    muted: "#5F6070",
    action: "#0C6F7C",
    onAction: "#FFFFFF",
    value: "#8A5F00",
    onValue: "#FFFFFF",
    success: "#22694C",
    art: ["#4C6648", "#2C6664", "#6F362C", "#42566F", "#654A70", "#6B5535"],
    artGround: "#FAFBFC",
    scrim: "rgba(11,11,14,.28)",
    shadow: "#101014",
  },
};

const esc = (value) =>
  String(value).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const n = (value) => {
  const rounded = Math.round(value * 100) / 100;
  return Number.isInteger(rounded) ? String(rounded) : String(rounded);
};
const rect = (x, y, w, h, fill, extra = "") =>
  `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="${fill}"${extra}/>`;
const round = (x, y, w, h, radius, fill, extra = "") =>
  `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" rx="${n(radius)}" fill="${fill}"${extra}/>`;
const line = (x1, y1, x2, y2, stroke, width = 1, extra = "") =>
  `<path d="M${n(x1)} ${n(y1)}H${n(x2)}" stroke="${stroke}" stroke-width="${n(width)}"${extra}/>`;
const circle = (cx, cy, radius, fill, extra = "") =>
  `<circle cx="${n(cx)}" cy="${n(cy)}" r="${n(radius)}" fill="${fill}"${extra}/>`;
const text = (x, y, value, options = {}) => {
  const {
    size = 12,
    weight = 400,
    fill = "#000",
    anchor = "start",
    mono = false,
    spacing = 0,
    opacity,
  } = options;
  const attrs = [
    `x="${n(x)}"`,
    `y="${n(y)}"`,
    `font-size="${n(size)}"`,
    weight !== 400 ? `font-weight="${weight}"` : "",
    anchor !== "start" ? `text-anchor="${anchor}"` : "",
    mono ? `font-family="${MONO}"` : `font-family="${SANS}"`,
    spacing ? `letter-spacing="${n(spacing)}"` : "",
    opacity !== undefined ? `opacity="${opacity}"` : "",
    `fill="${fill}"`,
  ]
    .filter(Boolean)
    .join(" ");
  return `<text ${attrs}>${esc(value)}</text>`;
};

/* ---------------------------------------------------------------- content --- */

/* docs/brand/IMAGERY.md §6: fictional, plausible, dull. */
const CARDS = [
  { provider: "Focus", name: "0001_a1111.png", dims: "1216 × 832", kind: "PNG" },
  { provider: "NovelAI", name: "0002_a1111.png", dims: "1024 × 1024", kind: "WEBP" },
  { provider: "Focus", name: "0003_a1111.png", dims: "1024 × 1024", kind: "PNG" },
  { provider: "NovelAI", name: "0004_a1111.png", dims: "832 × 832", kind: "PNG" },
  { provider: "InvokeAI", name: "0005_a1111.png", dims: "768 × 1024", kind: "PNG", stack: 3 },
  { provider: "InvokeAI", name: "0006_a1111.png", dims: "1024 × 832", kind: "PNG", star: true },
  { provider: "Focus", name: "0007_a1111.png", dims: "832 × 1152", kind: "PNG", stack: 3, selected: true },
  { provider: "ComfyUI", name: "0008_comfy.png", dims: "832 × 1024", kind: "PNG" },
  { provider: "Focus", name: "0009_a1111.png", dims: "1216 × 1024", kind: "JPEG", stack: 3 },
  { provider: "InvokeAI", name: "0010_a1111.png", dims: "1536 × 1152", kind: "PNG", stack: 3 },
  { provider: "ComfyUI", name: "0011_comfy.png", dims: "1024 × 1024", kind: "WEBP" },
  { provider: "NovelAI", name: "0012_a1111.png", dims: "1024 × 1216", kind: "PNG" },
  { provider: "InvokeAI", name: "0013_a1111.png", dims: "832 × 1024", kind: "PNG" },
  { provider: "WebUI", name: "0014_a1111.png", dims: "1024 × 1152", kind: "PNG", stack: 3 },
  { provider: "InvokeAI", name: "0015_a1111.png", dims: "832 × 1024", kind: "JPEG", stack: 3 },
  { provider: "ComfyUI", name: "0016_comfy.png", dims: "1216 × 832", kind: "PNG" },
  { provider: "Focus", name: "0017_a1111.png", dims: "1024 × 768", kind: "PNG" },
  { provider: "NovelAI", name: "0018_a1111.png", dims: "832 × 1152", kind: "WEBP" },
  { provider: "WebUI", name: "0019_a1111.png", dims: "1024 × 1024", kind: "PNG" },
  { provider: "InvokeAI", name: "0020_a1111.png", dims: "1216 × 832", kind: "PNG" },
];

const MODELS = [
  {
    name: "sdxl_base_1.0",
    images: "1264 images",
    titles: ["Studio Interior · SDXL", "Studio Interior SDXL"],
    detail: "Checkpoint · SDXL 1.0 · vv1.0",
    hash: "#4f9c1e02",
    actions: ["Refresh Civitai", "Filter Model"],
  },
  {
    name: "flux1-dev",
    images: "842 images",
    titles: ["Flux Dev · base"],
    detail: "",
    hash: "#8b2d6e41",
    actions: ["Look up on Civitai", "Filter Model"],
  },
  {
    name: "juggernautXL_v9",
    images: "512 images",
    titles: ["Juggernaut XL v9", "Juggernaut XL"],
    detail: "Checkpoint · SDXL 1.0 · vv9 · RunDiffusion Photo",
    hash: "#c71a3f58",
    actions: ["Refresh Civitai", "Filter Model"],
    update: "Update available · v9.1",
  },
];

/* ------------------------------------------------------------- fragments --- */

/* A schematic stand-in for the picture: a few blocks of the content palette over
   the art ground. Positions follow the frame's own aspect, so a tall 832 × 1152
   tile is composed for its height instead of being a small square floating in
   empty ground. Few shapes keep the file near 50 KB. */
function thumbArt(x, y, w, h, index, theme) {
  const art = theme.art;
  const first = art[index % art.length];
  const second = art[(index + 2) % art.length];
  const third = art[(index + 4) % art.length];
  const kind = index % 5;
  const s = Math.min(w, h);
  const cx = (offset) => x + w * offset;
  const cy = (offset) => y + h * offset;
  const parts = [];
  const block = (bw, bh, ox, oy, fill, opacity = 1) =>
    parts.push(
      rect(
        cx(ox) - bw / 2,
        cy(oy) - bh / 2,
        bw,
        bh,
        fill,
        ` rx="${n(Math.min(6, Math.min(bw, bh) / 8))}" opacity="${opacity}"`,
      ),
    );
  const disc = (radius, ox, oy, fill, opacity = 1) =>
    parts.push(circle(cx(ox), cy(oy), radius, fill, ` opacity="${opacity}"`));

  if (kind === 0) {
    disc(s * 0.17, 0.5, 0.33, first, 0.92);
    block(w * 0.54, s * 0.15, 0.5, 0.63, second, 0.9);
    block(w * 0.32, s * 0.09, 0.5, 0.86, third, 0.45);
  } else if (kind === 1) {
    disc(s * 0.13, 0.62, 0.24, second, 0.9);
    block(w * 0.48, s * 0.2, 0.42, 0.54, first, 0.85);
    block(w * 0.26, s * 0.14, 0.7, 0.65, third, 0.8);
    block(w * 0.4, s * 0.09, 0.46, 0.87, second, 0.4);
  } else if (kind === 2) {
    disc(s * 0.2, 0.36, 0.36, third, 0.75);
    disc(s * 0.2, 0.6, 0.46, first, 0.72);
    block(w * 0.58, s * 0.1, 0.5, 0.7, second, 0.85);
    block(w * 0.3, s * 0.08, 0.5, 0.88, third, 0.4);
  } else if (kind === 3) {
    parts.push(
      `<path d="M${n(cx(0.2))} ${n(cy(0.82))} Q${n(cx(0.5))} ${n(cy(0.2))} ${n(cx(0.82))} ${n(cy(0.68))}" fill="none" stroke="${second}" stroke-width="${n(s * 0.05)}" opacity=".72"/>`,
    );
    block(w * 0.3, s * 0.24, 0.5, 0.28, first, 0.8);
    block(w * 0.42, s * 0.09, 0.5, 0.9, third, 0.4);
  } else {
    block(w * 0.7, h * 0.64, 0.5, 0.5, first, 0.14);
    disc(s * 0.17, 0.5, 0.46, second, 0.9);
    block(w * 0.34, s * 0.08, 0.5, 0.83, third, 0.5);
  }
  return parts.join("");
}

function titleBar(theme) {
  const parts = [rect(0, 0, WIDTH, TITLEBAR, theme.canvas), line(0, TITLEBAR, WIDTH, TITLEBAR, theme.rule)];
  /* macOS window controls: the specimen depicts the macOS build. */
  const lights = ["#FF5F57", "#FEBC2E", "#28C840"];
  lights.forEach((color, index) => {
    parts.push(
      circle(22 + index * 20, TITLEBAR / 2, 6.5, color, ` stroke="${theme.shadow}" stroke-opacity=".18"`),
    );
  });
  /* Brand mark: two cyan squares and one amber, 7 px each. */
  const marks = [
    [104, 17, theme.action],
    [113, 17, theme.value],
    [104, 26, theme.action],
    [113, 26, theme.action],
  ];
  marks.forEach(([x, y, fill]) => parts.push(round(x, y, 7, 7, 1.5, fill)));
  parts.push(text(126, 29, "Omera", { size: 13.5, weight: 600, fill: theme.text }));
  parts.push(round(180, 16, 52, 18, 9, "none", ` stroke="${theme.action}" stroke-width="1"`));
  parts.push(text(206, 29, "v1.0.0", { size: 10, mono: true, fill: theme.action, anchor: "middle" }));

  let cursor = 258;
  for (const item of ["File", "Edit", "View", "Tools", "Help"]) {
    parts.push(text(cursor, 29, item, { size: 12.5, fill: theme.text2 }));
    cursor += item.length * 6.2 + 22;
  }

  /* Right edge: a macOS window keeps its controls on the left, so the bar ends
     with the build channel and nothing else. */
  parts.push(text(WIDTH - 24, 29, "studio", { size: 10.5, mono: true, fill: theme.muted, anchor: "end" }));
  return parts.join("");
}

function sectionLabel(theme, y, label) {
  return text(20, y, label, { size: 10, weight: 600, fill: theme.muted, spacing: 1.1 });
}

function sidebarRow(theme, y, options) {
  const { icon, label, count, selected, indent = 0, chevron, muted } = options;
  const parts = [];
  const x = 12 + indent;
  if (selected) {
    parts.push(round(x, y, SIDEBAR - 24, 32, 6, theme.hover));
    parts.push(round(0, y + 4, 2, 24, 1, theme.action));
  }
  const cy = y + 16;
  if (chevron) {
    parts.push(
      `<path d="M${n(x + 6)} ${n(cy - 3)}l3.4 3-3.4 3" fill="none" stroke="${theme.muted}" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>`,
    );
  }
  const iconX = x + (chevron ? 16 : 6);
  parts.push(rect(iconX, cy - 6, 12, 12, "none", ` rx="2.5" stroke="${selected ? theme.action : theme.muted}" stroke-width="1.2"`));
  parts.push(rect(iconX + 3, cy - 3, 6, 6, selected ? theme.action : "none", ` rx="1" stroke="${selected ? "none" : theme.muted}" stroke-width="1" opacity=".55"`));
  parts.push(
    text(iconX + 22, cy + 4, label, {
      size: 12.5,
      weight: selected ? 500 : 400,
      fill: muted ? theme.muted : selected ? theme.text : theme.text2,
    }),
  );
  if (count !== undefined) {
    parts.push(text(SIDEBAR - 18, cy + 4, count, { size: 10.5, mono: true, fill: theme.muted, anchor: "end" }));
  }
  return parts.join("");
}

function sidebar(theme) {
  const parts = [
    rect(0, TITLEBAR, SIDEBAR, GALLERY_BOTTOM - TITLEBAR, theme.panel),
    `<path d="M${SIDEBAR - 0.5} ${TITLEBAR}V${GALLERY_BOTTOM}" stroke="${theme.rule}" stroke-width="1"/>`,
  ];
  let y = TITLEBAR + 12;
  parts.push(sectionLabel(theme, y + 14, "LIBRARY"));
  y += 24;
  const rows = [
    { label: "All Images", count: 48, selected: true },
    { label: "Favorites", count: 8 },
    { label: "Sensitive (18+)", count: 0, muted: true },
  ];
  for (const row of rows) {
    parts.push(sidebarRow(theme, y, row));
    y += 34;
  }
  y += 10;
  parts.push(sectionLabel(theme, y + 10, "INBOX"));
  y += 20;
  parts.push(sidebarRow(theme, y, { label: "Inbox", count: 4 }));
  y += 44;
  parts.push(sectionLabel(theme, y + 10, "FOLDERS"));
  y += 20;
  for (const [label, count] of [["comfyui", 18], ["automatic1111", 20], ["invokeai", 10]]) {
    parts.push(sidebarRow(theme, y, { label, count, chevron: true }));
    y += 30;
  }
  y += 12;
  parts.push(sectionLabel(theme, y + 10, "SMART FOLDERS"));
  y += 20;
  parts.push(sidebarRow(theme, y, { label: "Wide shots", count: 16 }));
  y += 42;
  parts.push(sectionLabel(theme, y + 10, "ALBUMS"));
  y += 20;
  for (const [label, count] of [["Print studio", 12], ["Ceramics", 8]]) {
    parts.push(sidebarRow(theme, y, { label, count }));
    y += 30;
  }

  /* Tool rail at the foot of the sidebar, as the studio draws it. */
  const railTop = GALLERY_BOTTOM - 6 * 30 - 14;
  parts.push(line(SIDEBAR - 24, railTop - 10, 24, 0, theme.rule, 1).replace('stroke-width="1"', 'stroke-width="1"'));
  let rail = railTop;
  for (const label of ["Insights", "Auto-Tag", "Models", "Database", "Shortcuts"]) {
    const cy = rail + 15;
    parts.push(rect(24, cy - 5, 10, 10, "none", ` rx="2" stroke="${theme.muted}" stroke-width="1.1"`));
    parts.push(text(44, cy + 4, label, { size: 12, fill: label === "Models" ? theme.text : theme.text2 }));
    rail += 30;
  }
  return parts.join("");
}

/* The app ships three gallery layouts. The README shows the grid; the masonry
   variant exists so the waterfall can be judged at the same size and becomes the
   README's shape the moment the studio's default changes. */
const LAYOUT = process.env.OMERA_SPECIMEN_LAYOUT === "masonry" ? "masonry" : "grid";
const OUT_DIR = process.env.OMERA_SPECIMEN_OUT
  ? resolve(process.env.OMERA_SPECIMEN_OUT)
  : resolve("docs/screenshots");

function galleryHeader(theme) {
  const parts = [rect(GALLERY_X, TITLEBAR, GALLERY_W, 56, theme.canvas)];
  parts.push(text(GALLERY_X + 24, 82, "All Images", { size: 18, weight: 600, fill: theme.text }));
  parts.push(text(GALLERY_X + 122, 82, "48", { size: 12, mono: true, fill: theme.muted }));

  const searchX = GALLERY_X + 174;
  const searchW = 264;
  parts.push(round(searchX, 61, searchW, 30, 8, theme.raised, ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(circle(searchX + 16, 74, 5, "none", ` stroke="${theme.muted}" stroke-width="1.3"`));
  parts.push(`<path d="M${n(searchX + 20)} ${n(78)}l4 4" stroke="${theme.muted}" stroke-width="1.3" stroke-linecap="round"/>`);
  parts.push(
    text(searchX + 32, 79, "Search prompts, models, parameters…", { size: 11.5, fill: theme.muted }),
  );

  const filtersX = searchX + searchW + 16;
  parts.push(round(filtersX, 62, 78, 28, 7, "none", ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(`<path d="M${n(filtersX + 14)} ${n(72)}h10l-4 5v4l-2 1.5v-5.5z" fill="none" stroke="${theme.text2}" stroke-width="1.2" stroke-linejoin="round"/>`);
  parts.push(text(filtersX + 32, 80, "Filters", { size: 11.5, fill: theme.text2 }));

  const sortX = filtersX + 92;
  parts.push(round(sortX, 62, 122, 28, 7, "none", ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(text(sortX + 12, 80, "Date Modified", { size: 11.5, fill: theme.text2 }));
  parts.push(`<path d="M${n(sortX + 104)} ${n(74)}l4 4 4-4" fill="none" stroke="${theme.muted}" stroke-width="1.2" stroke-linecap="round"/>`);

  const arrowX = sortX + 132;
  parts.push(round(arrowX, 62, 28, 28, 7, theme.raised, ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(`<path d="M${n(arrowX + 14)} ${n(70)}v9m0 0l-3-3m3 3l3-3" fill="none" stroke="${theme.text2}" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>`);

  /* View switch: the active layout carries the raised ground and the cyan marks. */
  const viewX = arrowX + 40;
  ["grid", "masonry", "table"].forEach((kind, index) => {
    const x = viewX + index * 30;
    const active = kind === LAYOUT;
    if (active) parts.push(round(x, 62, 28, 28, 7, theme.hover));
    const inset = 8;
    if (kind === "grid") {
      for (let row = 0; row < 2; row += 1) {
        for (let col = 0; col < 2; col += 1) {
          parts.push(rect(x + inset + col * 6, 70 + row * 6, 5, 5, active ? theme.action : theme.text2, ' rx="1"'));
        }
      }
    } else if (kind === "masonry") {
      parts.push(rect(x + inset, 70, 5, 9, active ? theme.action : theme.text2, ' rx="1"'));
      parts.push(rect(x + inset + 6, 70, 5, 5, active ? theme.action : theme.text2, ' rx="1"'));
      parts.push(rect(x + inset + 6, 77, 5, 7, active ? theme.action : theme.text2, ' rx="1"'));
    } else {
      for (let row = 0; row < 3; row += 1) {
        parts.push(rect(x + inset, 70 + row * 5, 12, 2.5, active ? theme.action : theme.text2, ' rx="1"'));
      }
    }
  });

  const maskX = GALLERY_X + GALLERY_W - 128;
  parts.push(round(maskX, 62, 112, 28, 7, "none", ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(text(maskX + 12, 80, "Masking on", { size: 10.5, fill: theme.text2 }));
  parts.push(round(maskX + 78, 71, 22, 10, 5, theme.action));
  parts.push(circle(maskX + 95, 76, 3.4, theme.panel));
  return parts.join("");
}

/* `caption` is off by default in the next release, so the waterfall is drawn as
   bare tiles; the grid still labels each file. */
function drawCard(theme, card, index, x, y, cardW, thumb, caption = true) {
  const parts = [];
  const cardH = thumb + (caption ? 46 : 0);
  const cardBg = card.selected ? theme.raised : theme.panel;
  parts.push(round(x, y, cardW, cardH, 8, cardBg, ` stroke="${theme.rule}" stroke-width="1"`));
  /* Thumbnail: palette geometry on the inset ground, then a hairline. The art is
     composed for the frame the layout gives it. */
  const clipId = `t${index}`;
  parts.push(`<defs><clipPath id="${clipId}"><rect x="${n(x + 1)}" y="${n(y + 1)}" width="${n(cardW - 2)}" height="${n(thumb - 2)}" rx="7"/></clipPath></defs>`);
  parts.push(rect(x + 1, y + 1, cardW - 2, thumb - 2, theme.artGround));
  parts.push(`<g clip-path="url(#${clipId})">${thumbArt(x + 1, y + 1, cardW - 2, thumb - 2, index, theme)}</g>`);

  /* Provider chip: a scrim over the picture, so it reads on either theme. */
  const chipW = card.provider.length * 5.6 + 12;
  parts.push(round(x + 8, y + 8, chipW, 16, 4, "rgba(11,11,14,.74)"));
  parts.push(text(x + 14, y + 19, card.provider, { size: 9.5, weight: 500, fill: "#F2F4F7" }));
  if (card.stack) {
    parts.push(round(x + cardW - 34, y + 8, 26, 16, 4, theme.value));
    for (let bar = 0; bar < 3; bar += 1) {
      parts.push(round(x + cardW - 30 + bar * 4, y + 11, 3, 10, 1, theme.onValue, ' opacity=".9"'));
    }
    parts.push(text(x + cardW - 12, y + 19, card.stack, { size: 9.5, mono: true, fill: theme.onValue, anchor: "end" }));
  }
  if (card.star) {
    parts.push(
      `<path d="M${n(x + 16)} ${n(y + thumb - 18)}l2.6 5.2 5.7.8-4.1 4 1 5.7-5.2-2.7-5.2 2.7 1-5.7-4.1-4 5.7-.8z" fill="${theme.value}"/>`,
    );
  }

  if (caption) {
    parts.push(line(x + 1, y + thumb, x + cardW - 1, y + thumb, theme.rule));
    parts.push(text(x + 10, y + thumb + 18, card.name, { size: 10.5, mono: true, fill: theme.text2 }));
    parts.push(
      text(x + 10, y + thumb + 33, `${card.dims}  ·  ${card.kind}`, { size: 9.5, mono: true, fill: theme.muted }),
    );
  }
  if (card.selected) {
    parts.push(round(x - 0.5, y - 0.5, cardW + 1, cardH + 1, 8.5, "none", ` stroke="${theme.action}" stroke-width="2"`));
  }
  return parts.join("");
}

/** Its aspect comes from the file's own dimensions, which is what makes a
    waterfall read as a library instead of a pattern. */
function thumbHeight(card, cardW) {
  const [, width, height] = /(\d+)\s*×\s*(\d+)/.exec(card.dims) ?? [];
  if (!width || !height) return cardW;
  return Math.round((cardW * Number(height)) / Number(width));
}

function galleryBody(theme) {
  const parts = [rect(GALLERY_X, 104, GALLERY_W, GALLERY_BOTTOM - 104, theme.canvas)];
  const pad = 16;
  const gutter = 12;
  const columns = 5;
  const cardW = (GALLERY_W - pad * 2 - gutter * (columns - 1)) / columns;
  const startY = 104 + pad;

  if (LAYOUT === "masonry") {
    /* Shortest column receives the next card, as the studio's waterfall does. */
    const cursor = new Array(columns).fill(startY);
    CARDS.forEach((card, index) => {
      const column = cursor.indexOf(Math.min(...cursor));
      const x = GALLERY_X + pad + column * (cardW + gutter);
      const y = cursor[column];
      if (y > GALLERY_BOTTOM) return;
      const thumb = thumbHeight(card, cardW);
      parts.push(drawCard(theme, card, index, x, y, cardW, thumb, false));
      cursor[column] = y + thumb + gutter;
    });
  } else {
    const cardH = cardW + 46;
    CARDS.forEach((card, index) => {
      const column = index % columns;
      const row = Math.floor(index / columns);
      const x = GALLERY_X + pad + column * (cardW + gutter);
      const y = startY + row * (cardH + gutter);
      if (y > GALLERY_BOTTOM) return;
      parts.push(drawCard(theme, card, index, x, y, cardW, cardW));
    });
  }

  /* Floating selection bar: the one cyan moment on the screen. */
  const barW = 664;
  const barX = GALLERY_X + (GALLERY_W - barW) / 2;
  const barY = GALLERY_BOTTOM - 62;
  parts.push(round(barX + 2, barY + 6, barW, 44, 22, theme.shadow, ' opacity=".28"'));
  parts.push(round(barX, barY, barW, 44, 22, theme.raised, ` stroke="${theme.strong}" stroke-width="1"`));
  parts.push(circle(barX + 22, barY + 22, 5, theme.action));
  parts.push(text(barX + 34, barY + 26, "1 of 48 selected", { size: 11.5, weight: 500, fill: theme.text }));
  parts.push(text(barX + 34, barY + 39, "48 loaded items", { size: 9.5, mono: true, fill: theme.muted }));
  let bx = barX + 156;
  for (const label of ["Select loaded items", "Deselect", "Set Rating", "Favorite", "Tag", "More"]) {
    const w = label.length * 5.4 + 16;
    parts.push(round(bx, barY + 12, w, 22, 6, "none", ` stroke="${theme.rule}" stroke-width="1"`));
    parts.push(text(bx + w / 2, barY + 27, label, { size: 9.5, fill: theme.text2, anchor: "middle" }));
    bx += w + 6;
  }
  parts.push(round(bx, barY + 12, 54, 22, 6, "none", ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(text(bx + 27, barY + 27, "Trash", { size: 9.5, fill: theme.text2, anchor: "middle" }));
  return parts.join("");
}

function inspector(theme) {
  const x = WIDTH - INSPECTOR;
  const parts = [
    rect(x, TITLEBAR, INSPECTOR, GALLERY_BOTTOM - TITLEBAR, theme.panel),
    `<path d="M${x + 0.5} ${TITLEBAR}V${GALLERY_BOTTOM}" stroke="${theme.rule}" stroke-width="1"/>`,
  ];
  parts.push(text(x + 20, 78, "INSPECTOR", { size: 10, weight: 600, fill: theme.muted, spacing: 1.1 }));
  parts.push(`<path d="M${n(x + 244)} ${n(71)}l9 9m0-9l-9 9" stroke="${theme.muted}" stroke-width="1.2" stroke-linecap="round"/>`);

  /* Preview: the selected 832 × 1152 frame, letterboxed on the inset ground. */
  parts.push(round(x + 20, 92, INSPECTOR - 40, 146, 6, theme.inset, ` stroke="${theme.rule}" stroke-width="1"`));
  const boxW = 104;
  const boxH = 144 * 0.72;
  const boxX = x + 20 + (INSPECTOR - 40 - boxW) / 2;
  const boxY = 92 + (146 - boxH) / 2;
  parts.push(rect(boxX, boxY, boxW, boxH, theme.artGround));
  parts.push(circle(boxX + boxW * 0.42, boxY + boxH * 0.36, 18, theme.art[0], ' opacity=".9"'));
  parts.push(rect(boxX + boxW * 0.24, boxY + boxH * 0.56, 40, 20, theme.art[2], ' rx="5" opacity=".85"'));
  parts.push(circle(boxX + boxW * 0.66, boxY + boxH * 0.62, 16, theme.art[1], ' opacity=".8"'));

  parts.push(text(x + 20, 262, "0007_a1111.png", { size: 11.5, mono: true, fill: theme.text }));
  parts.push(text(x + 20, 278, "PNG  832 × 1152  ·  1.5 MB", { size: 9.5, mono: true, fill: theme.muted }));

  /* Rating: five amber stars, the value colour, never the action colour. */
  for (let index = 0; index < 5; index += 1) {
    const sx = x + 24 + index * 18;
    parts.push(
      `<path d="M${n(sx)} ${n(296)}l3.2 6.4 7 .9-5.1 5 1.3 7-6.4-3.4-6.4 3.4 1.3-7-5.1-5 7-.9z" fill="${theme.value}"/>`,
    );
  }
  let iconX = x + 24;
  for (const glyph of ["heart", "star", "folder", "download", "zoom", "spark"]) {
    const cy = 340;
    if (glyph === "heart") {
      parts.push(
        `<path d="M${n(iconX + 6)} ${n(cy + 5)}c-6-4-6-10 0-12 3-1 5 1 6 3 1-2 3-4 6-3 6 2 6 8 0 12l-6 4z" fill="none" stroke="${theme.text2}" stroke-width="1.2"/>`,
      );
    } else if (glyph === "star") {
      parts.push(`<path d="M${n(iconX + 6)} ${n(cy - 6)}l2.4 4.8 5.2.7-3.8 3.8 1 5.2-4.8-2.6-4.8 2.6 1-5.2-3.8-3.8 5.2-.7z" fill="none" stroke="${theme.text2}" stroke-width="1.1"/>`);
    } else if (glyph === "folder") {
      parts.push(rect(iconX, cy - 4, 12, 10, "none", ` rx="2" stroke="${theme.text2}" stroke-width="1.2"`));
    } else if (glyph === "download") {
      parts.push(`<path d="M${n(iconX + 6)} ${n(cy - 6)}v9m0 0l-3.5-3.5M${n(iconX + 6)} ${n(cy + 3)}l3.5-3.5M${n(iconX + 1)} ${n(cy + 6)}h10" stroke="${theme.text2}" stroke-width="1.2" stroke-linecap="round"/>`);
    } else if (glyph === "zoom") {
      parts.push(circle(iconX + 5, cy - 1, 4.5, "none", ` stroke="${theme.text2}" stroke-width="1.2"`));
      parts.push(`<path d="M${n(iconX + 8.5)} ${n(cy + 2.5)}l4 4" stroke="${theme.text2}" stroke-width="1.2" stroke-linecap="round"/>`);
    } else {
      parts.push(`<path d="M${n(iconX + 6)} ${n(cy - 6)}l1.6 3.8 3.9 1.6-3.9 1.6-1.6 3.8-1.6-3.8-3.9-1.6 3.9-1.6z" fill="none" stroke="${theme.text2}" stroke-width="1.1"/>`);
    }
    iconX += 24;
  }

  parts.push(sectionLabel(theme, 388, "GENERATION").replace('x="20"', `x="${n(x + 20)}"`));
  parts.push(text(x + INSPECTOR - 20, 388, "Foocus", { size: 10, fill: theme.muted, anchor: "end" }));

  parts.push(text(x + 20, 412, "Model", { size: 10.5, fill: theme.muted }));
  parts.push(text(x + INSPECTOR - 28, 412, "juggernautXL_v9", { size: 11, mono: true, fill: theme.text, anchor: "end" }));
  parts.push(circle(x + INSPECTOR - 18, 408, 2.2, theme.muted));

  parts.push(round(x + 20, 428, INSPECTOR - 40, 30, 6, "none", ` stroke="${theme.action}" stroke-width="1"`));
  /* The button glyph and its label sit on the action colour. */
  parts.push(rect(x + 74, 437, 11, 9, "none", ` rx="1.5" stroke="${theme.action}" stroke-width="1"`));
  parts.push(text(x + 92, 447, "Send to SD WebUI", { size: 10.5, fill: theme.action }));

  parts.push(text(x + 20, 486, "PROMPT", { size: 10, weight: 600, fill: theme.muted, spacing: 1.1 }));
  parts.push(text(x + INSPECTOR - 20, 486, "Copy Prompt", { size: 9.5, fill: theme.muted, anchor: "end" }));
  const prompt = ["a library reading room at dusk,", "warm pools of lamplight, deep", "graphite shadows, wide shot,", "architectural"];
  prompt.forEach((lineText, index) => {
    parts.push(text(x + 20, 508 + index * 17, lineText, { size: 11, fill: theme.text2 }));
  });

  parts.push(sectionLabel(theme, 592, "GENERATION PARAMETERS").replace('x="20"', `x="${n(x + 20)}"`));
  const params = [
    ["Model Hash", "a1b2c3"],
    ["Sampler", "dpmpp_2m_sde"],
    ["Steps", "28"],
    ["CFG Scale", "6.5"],
    ["Seed", "400000959"],
  ];
  params.forEach(([label, value], index) => {
    const y = 616 + index * 26;
    parts.push(text(x + 20, y, label, { size: 10.5, fill: theme.muted }));
    parts.push(text(x + INSPECTOR - 28, y, value, { size: 10.5, mono: true, fill: theme.text2, anchor: "end" }));
    parts.push(circle(x + INSPECTOR - 18, y - 4, 2, theme.muted));
  });
  return parts.join("");
}

function statusBar(theme) {
  const y = GALLERY_BOTTOM;
  const parts = [
    rect(0, y, WIDTH, STATUS, theme.canvas),
    line(0, y, WIDTH, y, theme.rule),
    circle(20, y + 13, 3.4, theme.success),
    text(28, y + 17, "Indexed · 48 items", { size: 10.5, fill: theme.muted }),
    round(118, y + 5, 96, 15, 7.5, "none", ` stroke="${theme.action}" stroke-width="1"`),
    text(166, y + 16, "Selected · 1 items", { size: 9.5, fill: theme.action, anchor: "middle" }),
    text(WIDTH / 2, y + 16, "SQLite v42 · omera.db", { size: 10, mono: true, fill: theme.muted, anchor: "middle" }),
    text(WIDTH - 8, y + 16, "Activity", { size: 10.5, fill: theme.muted, anchor: "end" }),
    circle(WIDTH - 56, y + 13, 3, theme.action),
    text(WIDTH - 64, y + 16, "ComfyUI", { size: 10.5, fill: theme.muted, anchor: "end" }),
    text(WIDTH - 112, y + 16, "Ready", { size: 10.5, fill: theme.muted, anchor: "end" }),
  ];
  return parts.join("");
}

function modelDialog(theme) {
  const dialogW = 780;
  const dialogH = 600;
  const x = (WIDTH - dialogW) / 2;
  const y = 116;
  const parts = [rect(0, 0, WIDTH, HEIGHT, theme.scrim)];
  parts.push(round(x + 3, y + 10, dialogW, dialogH, 12, theme.shadow, ' opacity=".34"'));
  parts.push(round(x, y, dialogW, dialogH, 12, theme.panel, ` stroke="${theme.strong}" stroke-width="1"`));

  parts.push(text(x + 24, y + 40, "Checkpoint Models Catalog & Hash Cache", { size: 15, weight: 600, fill: theme.text }));
  parts.push(`<path d="M${n(x + dialogW - 32)} ${n(y + 30)}l10 10m0-10l-10 10" stroke="${theme.muted}" stroke-width="1.3" stroke-linecap="round"/>`);

  parts.push(text(x + 24, y + 72, "IMPORT A1111 CACHE.JSON", { size: 9.5, weight: 600, fill: theme.muted, spacing: 1 }));
  parts.push(round(x + 24, y + 84, 424, 32, 7, theme.raised, ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(text(x + 38, y + 105, "/path/to/cache.json", { size: 11, mono: true, fill: theme.muted }));
  parts.push(round(x + 462, y + 84, 176, 32, 7, theme.action));
  parts.push(text(x + 550, y + 105, "Import A1111 cache.json", { size: 10.5, weight: 500, fill: theme.onAction, anchor: "middle" }));

  parts.push(round(x + 24, y + 132, 346, 32, 7, theme.raised, ` stroke="${theme.rule}" stroke-width="1"`));
  parts.push(circle(x + 42, y + 147, 5, "none", ` stroke="${theme.muted}" stroke-width="1.3"`));
  parts.push(`<path d="M${n(x + 46)} ${n(y + 151)}l4 4" stroke="${theme.muted}" stroke-width="1.3" stroke-linecap="round"/>`);
  parts.push(text(x + 58, y + 152, "Search models or hashes…", { size: 11, fill: theme.muted }));
  parts.push(text(x + dialogW - 24, y + 152, "6 / 6 Models", { size: 10.5, mono: true, fill: theme.muted, anchor: "end" }));

  let rowY = y + 184;
  for (const model of MODELS) {
    parts.push(round(x + 24, rowY, dialogW - 48, 120, 8, theme.raised, ` stroke="${theme.rule}" stroke-width="1"`));
    parts.push(text(x + 42, rowY + 30, model.name, { size: 12, mono: true, fill: theme.text }));

    /* Image count: a chip, because the catalog groups by checkpoint, not file. */
    const chipW = model.images.length * 5 + 14;
    parts.push(round(x + 48 + model.name.length * 7.2, rowY + 16, chipW, 18, 4, theme.hover));
    parts.push(text(x + 55 + model.name.length * 7.2, rowY + 29, model.images, { size: 9, mono: true, fill: theme.text2 }));

    model.titles.forEach((title, index) => {
      parts.push(text(x + 42, rowY + 54 + index * 18, title, { size: 11, fill: theme.text2 }));
    });
    const detailY = rowY + 54 + model.titles.length * 18;
    if (model.detail) parts.push(text(x + 42, detailY, model.detail, { size: 9.5, fill: theme.muted }));

    /* Hash: mono, cyan-tinted, the only coloured chip in the row. */
    const hashY = detailY + (model.update ? 18 : 10);
    const hashW = model.hash.length * 6 + 14;
    parts.push(round(x + 42, hashY, hashW, 20, 4, theme.hover));
    parts.push(text(x + 50, hashY + 14, model.hash, { size: 10, mono: true, fill: theme.action }));
    if (model.update) {
      const updateW = model.update.length * 5.2 + 16;
      parts.push(round(x + 42 + hashW + 8, hashY, updateW, 20, 4, "none", ` stroke="${theme.value}" stroke-width="1"`));
      parts.push(text(x + 50 + hashW + 8, hashY + 14, model.update, { size: 9.5, mono: true, fill: theme.value }));
    }

    model.actions.forEach((action, index) => {
      const buttonW = action.length * 5.2 + 22;
      const bx = x + dialogW - 24 - 12 - buttonW;
      const by = rowY + 20 + index * 34;
      parts.push(round(bx, by, buttonW, 28, 6, "none", ` stroke="${theme.rule}" stroke-width="1"`));
      parts.push(text(bx + buttonW / 2, by + 19, action, { size: 10, fill: theme.text2, anchor: "middle" }));
    });
    rowY += 132;
  }
  return parts.join("");
}

/* ------------------------------------------------------------------ build --- */

function documentBody(theme, options) {
  const { title, extra } = options;
  const parts = [
    rect(0, 0, WIDTH, HEIGHT, theme.canvas),
    titleBar(theme),
    sidebar(theme),
    galleryHeader(theme),
    galleryBody(theme),
    inspector(theme),
    statusBar(theme),
    extra ? modelDialog(theme) : "",
  ];
  /* The macOS window: 10 px corners, no shadow in flow, no drop behind it. */
  const shell = `<clipPath id="win"><rect x="0" y="0" width="${WIDTH}" height="${HEIGHT}" rx="10"/></clipPath>`;
  return `<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by scripts/build-readme-specimen.mjs; edit the script, not this file. -->
<svg xmlns="http://www.w3.org/2000/svg" width="${WIDTH}" height="${HEIGHT}" viewBox="0 0 ${WIDTH} ${HEIGHT}" role="img" aria-label="${esc(title)}">
<title>${esc(title)}</title>
<defs>${shell}</defs>
<g clip-path="url(#win)">
${parts.join("\n")}
<rect x="0.5" y="0.5" width="${WIDTH - 1}" height="${HEIGHT - 1}" rx="10" fill="none" stroke="${theme.strong}" stroke-opacity=".55"/>
</g>
</svg>
`;
}

const targets = [
  {
    file: LAYOUT === "masonry" ? "studio_masonry_dark.svg" : "studio_dark.svg",
    theme: "dark",
    title:
      LAYOUT === "masonry"
        ? "Omera studio, dark theme, masonry: the same library and inspector over a waterfall gallery"
        : "Omera studio, dark theme: library sidebar, gallery with one tile selected, inspector",
    extra: false,
  },
  {
    file: LAYOUT === "masonry" ? "studio_masonry_light.svg" : "studio_light.svg",
    theme: "light",
    title:
      LAYOUT === "masonry"
        ? "Omera studio, light theme, masonry: the same waterfall on the light ground"
        : "Omera studio, light theme: the same view and selection on the light ground",
    extra: false,
  },
  {
    file: "models_dark.svg",
    theme: "dark",
    title: "Omera Model Manager, dark theme: checkpoint rows with hashes and Civitai titles",
    extra: true,
  },
  {
    file: "models_light.svg",
    theme: "light",
    title: "Omera Model Manager, light theme: the same dialog on the light ground",
    extra: true,
  },
];

await mkdir(OUT_DIR, { recursive: true });
for (const target of targets) {
  const svg = documentBody(themes[target.theme], target);
  await writeFile(resolve(OUT_DIR, target.file), svg);
  const where = OUT_DIR.replace(resolve("."), "").replace(/^[\\/]/, "");
  process.stdout.write(`wrote ${where ? `${where}/` : ""}${target.file}  ${(svg.length / 1024).toFixed(0)} KB\n`);
}