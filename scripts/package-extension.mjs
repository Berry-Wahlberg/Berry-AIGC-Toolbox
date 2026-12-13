// Package the Omera Capture browser extension for release.
//
// The extension is *not* an installer: `update-signing.mjs` signs only
// `.exe/.msi/.dmg/.AppImage/.deb/.rpm` with the updater key, and
// `release-update-assets.mjs` asserts exactly the three platform installers.
// The zips therefore get their own step, and a plain SHA-256 sum instead of an
// updater signature — the browser verifies the extension's own code integrity
// from the zip, and the sum lets a user or the docs page confirm the download.
//
// Usage:
//   node scripts/package-extension.mjs            # build into dist-extension/
//   node scripts/package-extension.mjs --check    # verify the tree packages cleanly
//   node scripts/package-extension.mjs --upload   # upload to the draft release
//
// Produces:
//   omera-capture.zip                  fixed name, the in-app download link
//   omera-capture-<version>.zip        versioned, for the release notes
//   omera-capture.zip.sha256           sums for both archives in one file
//
// The archive root contains the extension itself (`manifest.json` at the top),
// so unzipping produces a folder that `chrome://extensions` → "Load unpacked"
// accepts with no rearranging.

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, cpSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { writeZip } from "./zip.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const source = join(root, "extension/capture");
const outputDir = join(root, "dist-extension");

// Everything the browser loads. A source map, a stray `.DS_Store` or a test
// fixture must not ship, so the list is explicit rather than "whatever is in
// the folder".
export const INCLUDED = [
  "manifest.json",
  "background.js",
  "popup.html",
  "popup.css",
  "popup.js",
  "icons/16.png",
  "icons/32.png",
  "icons/48.png",
  "icons/128.png",
];

export const REQUIRED_MANIFEST_FIELDS = ["manifest_version", "name", "version", "key"];

/** Read and validate the manifest the archive will carry. */
export function readManifest(dir = source) {
  const path = join(dir, "manifest.json");
  if (!existsSync(path)) throw new Error(`Missing ${path}`);
  const manifest = JSON.parse(readFileSync(path, "utf8"));
  for (const field of REQUIRED_MANIFEST_FIELDS) {
    if (!manifest[field]) throw new Error(`manifest.json is missing ${field}`);
  }
  if (manifest.manifest_version !== 3) throw new Error("The extension must be Manifest V3");
  if (!/^\d+\.\d+\.\d+$/.test(manifest.version))
    throw new Error(`manifest.json version "${manifest.version}" is not MAJOR.MINOR.PATCH`);
  if (typeof manifest.key !== "string" || manifest.key.length < 100)
    throw new Error("manifest.json needs a fixed key so the extension id survives reinstalls");

  // One network destination: loopback. A wider host permission would let the
  // extension reach the internet, which the privacy policy rules out.
  const hosts = manifest.host_permissions || [];
  if (hosts.length !== 1 || !/^http:\/\/127\.0\.0\.1\/\*$/.test(hosts[0]))
    throw new Error("host_permissions must be exactly http://127.0.0.1/*");
  const permissions = manifest.permissions || [];
  if (permissions.includes("<all_urls>")) throw new Error("Broad permissions are not allowed");
  if (permissions.includes("tabs")) throw new Error("activeTab is enough for a context-menu capture");
  for (const permission of permissions) {
    if (!["contextMenus", "storage", "activeTab", "scripting", "notifications"].includes(permission))
      throw new Error(`Unexpected permission: ${permission}`);
  }

  const missing = INCLUDED.filter((file) => !existsSync(join(dir, file)));
  if (missing.length) throw new Error(`Missing extension files: ${missing.join(", ")}`);
  for (const file of INCLUDED) {
    const stats = statSync(join(dir, file));
    if (!stats.isFile() || stats.size === 0) throw new Error(`${file} is empty or not a file`);
  }
  return manifest;
}

/** Stage a clean copy holding only INCLUDED. */
export function stage(dir = source, stageDir = join(outputDir, "stage")) {
  rmSync(stageDir, { recursive: true, force: true });
  mkdirSync(stageDir, { recursive: true });
  for (const file of INCLUDED) {
    const target = join(stageDir, file);
    mkdirSync(join(target, ".."), { recursive: true });
    cpSync(join(dir, file), target);
  }
  return stageDir;
}

// `zip`/`unzip` are not present on Windows runners or minimal Linux images, so
// the archive is written in Node. One fixed timestamp keeps the two builds
// byte-identical, which is what the sum file and the test rely on.
const ZIP_EPOCH = new Date(Date.UTC(2026, 0, 1, 0, 0, 0));

function build(stageDir, archive) {
  const entries = INCLUDED.map((name) => ({ name, data: join(stageDir, name) }));
  writeZip(archive, entries, { modified: ZIP_EPOCH });
}

export function sha256(file) {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}

/** Build both archives and the sum file. Returns their absolute paths. */
export function packageExtension(options = {}) {
  const dir = options.dir || source;
  const out = options.outputDir || outputDir;
  const manifest = readManifest(dir);
  mkdirSync(out, { recursive: true });
  const stageDir = stage(dir, join(out, "stage"));

  const fixed = join(out, "omera-capture.zip");
  const versioned = join(out, `omera-capture-${manifest.version}.zip`);
  for (const archive of [fixed, versioned]) rmSync(archive, { force: true });
  build(stageDir, fixed);
  build(stageDir, versioned);

  const sums = [fixed, versioned]
    .map((file) => `${sha256(file)}  ${basename(file)}`)
    .join("\n");
  writeFileSync(join(out, "omera-capture.zip.sha256"), `${sums}\n`);
  rmSync(stageDir, { recursive: true, force: true });
  return { manifest, fixed, versioned, sums };
}

function upload(release) {
  const tag = release || process.env.RELEASE_TAG;
  const repository = process.env.GITHUB_REPOSITORY;
  if (!tag || !repository) throw new Error("A release tag and GITHUB_REPOSITORY are required to upload");
  const { fixed, versioned } = packageExtension();
  const sums = join(outputDir, "omera-capture.zip.sha256");
  // The draft release exists once a platform build has run; publishing the zip
  // before that would fail with "release not found" for no reason.
  const exists = spawnSync("gh", ["release", "view", tag, "--repo", repository], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
  if (exists.error || exists.status !== 0)
    throw new Error(`Release ${tag} does not exist yet: ${exists.error?.message || exists.stderr || exists.status}`);
  const args = ["release", "upload", tag, fixed, versioned, sums, "--clobber", "--repo", repository];
  const result = spawnSync("gh", args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  if (result.error || result.status !== 0)
    throw new Error(`Extension upload failed: ${result.error?.message || result.stderr || result.status}`);
  console.log(`Uploaded ${basename(fixed)}, ${basename(versioned)} and the SHA-256 sums to ${tag}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const command = process.argv[2];
    if (command === "--check") {
      const manifest = readManifest();
      console.log(`Extension ${manifest.version} is complete: ${INCLUDED.length} files, loopback-only permissions`);
    } else if (command === "--upload") {
      upload(process.argv[3]);
    } else {
      const result = packageExtension();
      console.log(`Packaged extension ${result.manifest.version}`);
      console.log(result.sums.split("\n").map((line) => `  ${line}`).join("\n"));
    }
  } catch (error) {
    console.error(error.message || error);
    process.exit(1);
  }
}
