#!/usr/bin/env node
/**
 * Render the site's link card.
 *
 * docs/brand/BRAND_GUIDELINES.md §3.1 and §3.4: an Open Graph / Twitter card is
 * a 1200 × 630 PNG, never an SVG and never a raw application screenshot — a
 * screenshot cropped to that ratio loses the interface to the crop. The card is
 * therefore the identity's own composition: the lockup on the frame ground, the
 * product sentence, and one mono line of facts, flat and without a gradient.
 *
 *   node scripts/generate-og-card.mjs
 *
 * Writes site/assets/og/omera-link-card.png. Set CHROME_PATH to override the
 * browser. Nothing here is hand-drawn: the HTML imports the vendored token file
 * and the committed logo artwork, so the card cannot drift from the application.
 */
import { spawn } from "node:child_process";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const WIDTH = 1200;
const HEIGHT = 630;
const OUT_FILE = resolve("site/assets/og/omera-link-card.png");
const HTML_FILE = resolve("node_modules/.cache/omera-og-card.html");
const PROFILE = resolve("node_modules/.cache/omera-og-profile");
const PORT = Number(process.env.CDP_PORT ?? 9335);

const CHROME_CANDIDATES = [
  process.env.CHROME_PATH,
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/Applications/Chromium.app/Contents/MacOS/Chromium",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/usr/bin/chromium-browser",
  "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
];

function chromeBinary() {
  const found = CHROME_CANDIDATES.find((candidate) => candidate && existsSync(candidate));
  if (!found) throw new Error("Chrome not found. Set CHROME_PATH to a Chrome or Chromium binary.");
  return found;
}

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** The card document. The token file is inlined verbatim so the card reads
 *  exactly the colours the site and the application read, and cannot drift. */
function cardHtml({ tokens, logoUrl, fontDirUrl }) {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<style>
${tokens}
</style>
<style>
  @font-face {
    font-family: "Inter";
    src: url("${fontDirUrl}/inter-var.woff2") format("woff2");
    font-weight: 100 900;
    font-style: normal;
  }
  @font-face {
    font-family: "JetBrains Mono";
    src: url("${fontDirUrl}/jetbrains-mono-var.woff2") format("woff2");
    font-weight: 100 800;
    font-style: normal;
  }
  * { box-sizing: border-box; }
  html, body { margin: 0; width: ${WIDTH}px; height: ${HEIGHT}px; }
  body {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 64px 80px 56px;
    background: var(--om-graphite-950);
    color: var(--om-text-primary);
    font-family: var(--om-font-sans);
    -webkit-font-smoothing: antialiased;
  }
  .lockup { display: block; height: 40px; width: auto; flex: none; }
  /* The sentence sits at the foot of the card, so the lockup owns the top. */
  .spacer { flex: 1 1 auto; }
  h1 {
    margin: 0 0 40px;
    max-width: 22ch;
    font-size: var(--om-fs-display-2);
    line-height: var(--om-lh-display-2);
    font-weight: var(--om-fw-display-2);
    letter-spacing: var(--om-tracking-display-2);
    color: var(--om-text-primary);
  }
  .foot {
    display: flex;
    align-self: stretch;
    align-items: baseline;
    justify-content: space-between;
    gap: 32px;
    padding-top: 20px;
    border-top: 1px solid var(--om-graphite-700);
  }
  .facts {
    font-family: var(--om-font-mono);
    font-size: var(--om-fs-mono-ui);
    line-height: var(--om-lh-mono-ui);
    font-weight: var(--om-fw-mono-ui);
    letter-spacing: var(--om-tracking-mono-ui);
    color: var(--om-text-muted);
    text-transform: uppercase;
  }
  .domain {
    font-family: var(--om-font-mono);
    font-size: var(--om-fs-mono-ui);
    line-height: var(--om-lh-mono-ui);
    font-weight: var(--om-fw-mono-ui);
    letter-spacing: var(--om-tracking-mono-ui);
    color: var(--om-text-muted);
  }
</style>
</head>
<body>
  <img class="lockup" src="${logoUrl}" alt="Omera" />
  <div class="spacer"></div>
  <h1>Your AI image library, kept on your own disk.</h1>
  <div class="foot">
    <span class="facts">Windows &middot; macOS &middot; Linux</span>
    <span class="domain">berryuiki.github.io/Omera</span>
  </div>
</body>
</html>`;
}

async function fetchJson(path) {
  const response = await fetch(`http://127.0.0.1:${PORT}${path}`);
  if (!response.ok) throw new Error(`${path} -> ${response.status}`);
  return response.json();
}

function connect(wsUrl) {
  const socket = new WebSocket(wsUrl);
  const pending = new Map();
  let nextId = 0;
  socket.addEventListener("message", (message) => {
    const payload = JSON.parse(message.data);
    if (payload.id === undefined) return;
    const entry = pending.get(payload.id);
    if (!entry) return;
    pending.delete(payload.id);
    if (payload.error) entry.reject(new Error(payload.error.message));
    else entry.resolve(payload.result);
  });
  return new Promise((ready, fail) => {
    socket.addEventListener("open", () =>
      ready({
        send(method, params = {}) {
          const id = ++nextId;
          socket.send(JSON.stringify({ id, method, params }));
          return new Promise((res, rej) => pending.set(id, { resolve: res, reject: rej }));
        },
        close() { socket.close(); },
      }),
    );
    socket.addEventListener("error", () => fail(new Error(`Could not open ${wsUrl}`)));
  });
}

async function main() {
  await mkdir(resolve("node_modules/.cache"), { recursive: true });
  await mkdir(resolve("site/assets/og"), { recursive: true });
  await rm(PROFILE, { recursive: true, force: true });

  const fonts = pathToFileURL(resolve("src/assets/fonts")).href;
  const logo = pathToFileURL(resolve("docs/brand/assets/logos/omera-primary-on-dark.svg")).href;
  // A missing token file is a build error, not an unstyled card.
  const tokens = await readFile(resolve("src/design-tokens/tokens.css"), "utf-8");
  const html = cardHtml({ tokens, logoUrl: logo, fontDirUrl: fonts });
  await writeFile(HTML_FILE, html);

  const chrome = spawn(
    chromeBinary(),
    [
      "--headless=new",
      `--remote-debugging-port=${PORT}`,
      `--user-data-dir=${PROFILE}`,
      "--hide-scrollbars",
      "--force-color-profile=srgb",
      "--allow-file-access-from-files",
      "--no-first-run",
      "--no-default-browser-check",
      "about:blank",
    ],
    { stdio: "ignore" },
  );

  try {
    let pageTarget;
    for (let attempt = 0; attempt < 80 && !pageTarget; attempt += 1) {
      await sleep(250);
      try {
        const targets = await fetchJson("/json/list");
        pageTarget = targets.find((target) => target.type === "page");
      } catch {
        /* browser still starting */
      }
    }
    if (!pageTarget) throw new Error("Chrome did not expose a page target.");

    const client = await connect(pageTarget.webSocketDebuggerUrl);
    await client.send("Page.enable");
    await client.send("Emulation.setDeviceMetricsOverride", {
      width: WIDTH,
      height: HEIGHT,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await client.send("Page.navigate", { url: pathToFileURL(HTML_FILE).href });
    // Fonts load off disk; 1.2 s is the same allowance the site capture uses.
    await sleep(1500);

    const { data } = await client.send("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: false,
      fromSurface: true,
    });
    await writeFile(OUT_FILE, Buffer.from(data, "base64"));
    client.close();
    process.stdout.write(`wrote ${OUT_FILE}\n`);
  } finally {
    chrome.kill("SIGTERM");
  }
}

main().catch((error) => {
  process.stderr.write(`${error.message}\n`);
  process.exitCode = 1;
});
