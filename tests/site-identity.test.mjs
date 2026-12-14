import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

/**
 * The website and the README are part of the product's identity, not a separate
 * design. These assertions keep them on the same token layer as the application
 * (docs/brand/DESIGN_SYSTEM.md, docs/brand/BRAND_GUIDELINES.md §3.1).
 */

const root = path.resolve(process.cwd());
const read = (file) => fs.readFileSync(path.join(root, file), "utf-8");

test("the site stylesheet imports the vendored token file and holds no colour literal", () => {
  const siteCss = read("site/assets/site.css");
  // Every colour comes through a custom property. Named CSS colours and hex
  // values are the two ways a literal sneaks in.
  assert.doesNotMatch(siteCss, /#[0-9A-Fa-f]{3,8}\b/, "site.css contains a hex colour");
  assert.doesNotMatch(siteCss, /\b(?:rgb|hsl)a?\(/, "site.css contains a functional colour");
  assert.doesNotMatch(
    siteCss,
    /:\s*(?:white|black|red|green|blue|gray|grey|silver|maroon|navy|teal|olive|purple|fuchsia|lime|aqua|yellow|orange)\b/i,
    "site.css names a CSS colour",
  );
  assert.match(siteCss, /var\(--om-[a-z0-9-]+\)/, "site.css does not consume tokens");
});

test("the site's token file is the application's token file, byte for byte", () => {
  const vendored = fs.readFileSync(path.join(root, "site/assets/tokens.css"));
  const source = fs.readFileSync(path.join(root, "src/design-tokens/tokens.css"));
  assert.deepEqual(
    vendored,
    source,
    "site/assets/tokens.css has drifted from src/design-tokens/tokens.css; copy it again",
  );
});

test("the site serves fonts from its own origin, never a CDN", () => {
  const index = read("site/index.html");
  assert.doesNotMatch(index, /fonts\.googleapis\.com|fonts\.gstatic\.com|cdn\.jsdelivr\.net|unpkg\.com|cdnjs/);
  assert.doesNotMatch(read("site/privacy.html"), /fonts\.googleapis\.com|cdn\.jsdelivr\.net/);
  // Both faces are declared in the site's own stylesheet, from its own directory.
  const siteCss = read("site/assets/site.css");
  assert.match(siteCss, /@font-face[\s\S]*url\("\.\/fonts\/inter-var\.woff2"\)/);
  assert.match(siteCss, /@font-face[\s\S]*url\("\.\/fonts\/jetbrains-mono-var\.woff2"\)/);
  assert.match(index, /href="assets\/tokens\.css"/);
  assert.match(index, /href="assets\/site\.css"/);
});

test("every asset the site references exists in the published directory", () => {
  for (const page of ["site/index.html", "site/privacy.html"]) {
    const html = read(page);
    const references = [...html.matchAll(/(?:src|href)="((?!https?:|#|mailto:)[^"]+)"/g)].map((m) => m[1]);
    for (const reference of references) {
      const target = path.resolve(path.dirname(path.join(root, page)), reference);
      assert.ok(fs.existsSync(target), `${page} references a missing file: ${reference}`);
    }
  }
});

test("the site uses the identity's logo artwork rather than the retired icon", () => {
  const index = read("site/index.html");
  assert.match(index, /assets\/logos\/omera-primary-on-dark\.svg/);
  assert.match(index, /assets\/logos\/omera-wordmark-on-dark\.svg/);
  for (const retired of ["app-icon.svg", "app-icon.png", "logo.png"]) {
    assert.doesNotMatch(index, new RegExp(retired.replace(".", "\\.")), `site still references ${retired}`);
  }
  assert.ok(!fs.existsSync(path.join(root, "site/app-icon.svg")), "the retired icon is still published");
});

test("the site carries all seven locales and asks no third party for anything", () => {
  const index = read("site/index.html");
  for (const locale of ["en", "zh-CN", "zh-TW", "ja", "de", "fr", "es"]) {
    const key = locale.includes("-") ? `"${locale}"` : `"?${locale}"?`;
    assert.match(index, new RegExp(`^\\s*${key}:\\s*\\{`, "m"), `missing locale ${locale}`);
  }
  // Only the Pages host and GitHub are contacted, and only on demand.
  const external = [...index.matchAll(/https?:\/\/([^/"']+)/g)].map((m) => m[1]);
  const permitted = new Set([
    "github.com",
    "api.github.com",
    "img.shields.io",
    "berryuiki.github.io",
    "schema.org",
    "www.apache.org",
  ]);
  for (const host of external) {
    assert.ok(permitted.has(host), `site/index.html contacts an unlisted host: ${host}`);
  }
});

test("every README shows the same screenshot set and no retired mockup", () => {
  const readmes = ["README.md", "README.zh-CN.md", "README.zh-TW.md", "README.ja.md"];
  for (const readme of readmes) {
    const contents = read(readme);
    assert.match(contents, /docs\/screenshots\/studio_dark\.svg/, `${readme} lacks the studio screenshot`);
    assert.match(contents, /docs\/screenshots\/studio_light\.svg/, `${readme} lacks the light studio screenshot`);
    assert.match(contents, /docs\/screenshots\/models_dark\.svg/, `${readme} lacks the Model Manager`);
    assert.match(contents, /docs\/screenshots\/models_light\.svg/, `${readme} lacks the light Model Manager`);
    assert.match(contents, /docs\/screenshots\/architecture_dark\.svg/, `${readme} lacks the architecture diagram`);
    assert.match(contents, /docs\/screenshots\/roadmap_status_dark\.svg/, `${readme} lacks the roadmap diagram`);
    assert.doesNotMatch(contents, /docs\/screenshots\/gui_/, `${readme} still shows a retired mockup`);
    assert.match(contents, /docs\/brand\/assets\/logos\/omera-primary-on-dark\.svg/, `${readme} lacks the lockup`);
  }
});

test("the screenshot and diagram files the READMEs point at exist", () => {
  for (const file of [
    "docs/screenshots/studio_dark.svg",
    "docs/screenshots/studio_light.svg",
    "docs/screenshots/models_dark.svg",
    "docs/screenshots/models_light.svg",
    "docs/screenshots/gallery_dark.png",
    "docs/screenshots/architecture_dark.svg",
    "docs/screenshots/architecture_light.svg",
    "docs/screenshots/roadmap_status_dark.svg",
    "docs/screenshots/roadmap_status_light.svg",
  ]) {
    assert.ok(fs.existsSync(path.join(root, file)), `missing ${file}`);
  }
});

test("the site serves the same specimens as the README", () => {
  for (const [doc, site] of [
    ["docs/screenshots/studio_dark.svg", "site/assets/shots/studio-dark.svg"],
    ["docs/screenshots/models_dark.svg", "site/assets/shots/models-dark.svg"],
  ]) {
    assert.ok(fs.existsSync(path.join(root, site)), `missing ${site}`);
    /* Copies drift, so the site file must be byte-identical to the specimen. */
    assert.equal(read(site), read(doc), `${site} is not the specimen, rebuild and recopy`);
  }
  const page = read("site/index.html");
  assert.match(page, /assets\/shots\/studio-dark\.svg/, "the site hero still points at a PNG capture");
  assert.match(page, /class="shot is-specimen"/, "the hero figure does not drop its own frame");
  assert.doesNotMatch(page, /assets\/shots\/studio-dark\.png/, "the site still loads the old capture");
});

test("the README specimens are drawn vectors, not resampled captures", () => {
  for (const name of ["studio_dark", "studio_light", "models_dark", "models_light"]) {
    const file = `docs/screenshots/${name}.svg`;
    const svg = read(file);
    assert.match(svg, /Generated by scripts\/build-readme-specimen\.mjs/, `${file} lacks the generator banner`);
    assert.match(svg, /width="1440" height="900"/, `${file} is not the 1440 × 900 frame`);
    assert.doesNotMatch(svg, /<image|data:image/, `${file} embeds a raster`);
    assert.doesNotMatch(svg, /<linearGradient|<radialGradient|<filter|xlink:href/, `${file} reaches for a gradient, a filter or an outside file`);
    assert.doesNotMatch(svg, /url\((?!#)/, `${file} loads a resource`);
    /* A specimen is a drawing, so it must stay small: a megabyte means someone
       committed a trace of a capture instead of the generator's output. */
    assert.ok(svg.length < 200_000, `${file} is ${svg.length} bytes; that is not a drawing`);
  }
});

test("the generated diagrams are flat and use only identity colours", () => {
  const colors = JSON.parse(read("src/design-tokens/colors.json"));
  const allowed = new Set(
    Object.values(colors.primitive)
      .flatMap((ramp) => Object.values(ramp))
      .map((value) => value.toUpperCase()),
  );
  /* The dark theme's semantic values are what the diagrams actually paint with;
     they resolve to primitives but two (text.primary, line.rule) are their own
     steps, so the set is primitives plus the semantic table. */
  const collect = (node) => {
    for (const value of Object.values(node)) {
      if (typeof value === "string") allowed.add(value.toUpperCase());
      else if (value && typeof value === "object") collect(value);
    }
  };
  collect(colors.semantic.dark);
  collect(colors.semantic.light);

  for (const file of [
    "docs/screenshots/architecture_dark.svg",
    "docs/screenshots/architecture_light.svg",
    "docs/screenshots/roadmap_status_dark.svg",
    "docs/screenshots/roadmap_status_light.svg",
  ]) {
    const svg = read(file);
    assert.doesNotMatch(svg, /<linearGradient|<radialGradient|feDropShadow|filter=|url\(#/, `${file} has a gradient or a filter`);
    const colours = [...svg.matchAll(/(?:fill|stroke)="(#[0-9A-Fa-f]{3,8})"/g)].map((m) => m[1]);
    for (const colour of colours) {
      assert.ok(allowed.has(colour.toUpperCase()), `${file} uses a colour outside the palette: ${colour}`);
    }
    assert.match(svg, /Generated by scripts\/generate-readme-diagrams\.mjs/, `${file} lacks the generator banner`);
  }
});

test("the old Berry wordmark and the pre-identity greyscale heading are gone", () => {
  for (const readme of ["README.md", "README.zh-CN.md", "README.zh-TW.md", "README.ja.md"]) {
    const contents = read(readme);
    assert.doesNotMatch(contents, /🍇/, `${readme} still opens with the grape`);
    assert.doesNotMatch(contents, /v0\.5\.0/, `${readme} still advertises 0.5.0`);
  }
});
