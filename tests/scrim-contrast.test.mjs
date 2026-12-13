import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

/**
 * A scrim sits on top of a picture — thumbnails, previews, a compare HUD.
 * It is a fixed translucent black in every theme (src/style.css), because the
 * artwork underneath is arbitrary. That means anything written on a scrim is
 * also fixed: the theme's own text tokens invert underneath it, so a light
 * theme turns a badge into ink on black.
 *
 * This guards the class, not one rule. A regression here is invisible in the
 * dark theme, which is why it survived as long as it did.
 */

const root = path.resolve(process.cwd());
const read = (file) => fs.readFileSync(path.join(root, file), "utf-8");

/** Theme-flipping tokens. None of these may colour text on a scrim. */
const THEMED_TEXT = [
  "--om-text-primary",
  "--om-text-secondary",
  "--om-text-muted",
  "--om-text-disabled",
  "--om-signal-value", // the theme moves the value step; amber-600 is the scrim step
  "--color-text-primary",
  "--color-text-secondary",
  "--color-text-muted",
  "--color-on-accent", // light theme resolves this to white, which is not on-scrim either
  "--om-paper-50", // correct value, but it reaches the same result by accident
];

function styleSources() {
  const files = [];
  for (const entry of fs.readdirSync(path.join(root, "src/components"))) {
    if (entry.endsWith(".vue")) files.push(`src/components/${entry}`);
  }
  files.push("src/App.vue");
  return files;
}

/** Pull out balanced `selector { ... }` blocks; a component file has no nesting
 *  deeper than that, and at-rule bodies are skipped by matching on `{`. */
function rules(source) {
  const found = [];
  const selector = /(?:^|\})\s*([^{}@;]+?)\s*\{([^{}]*)\}/g;
  let match;
  while ((match = selector.exec(source)) !== null) {
    const [, name, body] = match;
    if (!name || name.startsWith("@")) continue;
    found.push({ selector: name.trim(), body });
  }
  return found;
}

test("text on a scrim never uses a token that flips with the theme", () => {
  const offenders = [];
  for (const file of styleSources()) {
    for (const { selector, body } of rules(read(file))) {
      const rules = body.split(";").map((line) => line.trim()).filter(Boolean);
      const backgrounds = rules.find((line) => /^background(?:-color)?:/.test(line));
      if (!backgrounds || !backgrounds.includes("var(--om-scrim)")) continue;
      // `.counter-style`-like shorthands (e.g. a shadow) are not a surface.
      if (!/^background(?:-color)?:\s*var\(--om-scrim\)/.test(backgrounds)) continue;
      const colour = rules.find((line) => /^color:/.test(line));
      if (!colour) continue;
      const token = THEMED_TEXT.find((name) => colour.includes(name));
      if (token) offenders.push(`${file} → ${selector} sets color: ${token}`);
    }
  }
  assert.deepEqual(offenders, [], `scrim text uses a themed token:\n  ${offenders.join("\n  ")}`);
});

test("the on-scrim text token is fixed, and the scrim itself stays dark in both themes", () => {
  const css = read("src/style.css");
  assert.match(css, /--color-on-scrim:\s*var\(--om-paper-50\)/, "the on-scrim text token is missing");
  // It is defined once, on the root, and no theme block redefines it.
  const lightBlock = css.slice(css.indexOf(':root[data-theme="light"]'));
  const lightEnd = lightBlock.indexOf("}");
  assert.doesNotMatch(
    lightBlock.slice(0, lightEnd),
    /--color-on-scrim:/,
    "the light theme redefines the on-scrim text colour, which un-fixes it",
  );
  // The scrim keeps one value: it must not move with the theme either.
  assert.equal(
    [...css.matchAll(/--om-scrim:\s*([^;]+);/g)].map((m) => m[1].trim()).length,
    1,
    "the scrim value is declared more than once, so it could differ per theme",
  );
});
