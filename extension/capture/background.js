// Omera Capture — service worker.
//
// One network destination: http://127.0.0.1:<port>. Nothing is sent anywhere
// else and no page data leaves the machine.
//
// Permissions are deliberately narrow. There is no persistent content script
// and no `<all_urls>`: the extension asks for `activeTab` + `scripting` and
// injects two small functions only after the user right-clicks an image —
// one to resolve the `srcset`/`<picture>` source the user actually sees, one
// to draw the toast. `host_permissions` names `127.0.0.1` and nothing else.
//
// A capture has two paths:
//  1. hand the absolute image URL to the endpoint, which fetches it;
//  2. when the host blocks hotlinking, fetch the bytes through the page and
//     POST them instead.
// The toast says which path ran, so a failure is diagnosable.

const DEFAULT_PORT = 8724;
const MAX_BYTES = 64 * 1024 * 1024;
const VERSION = chrome.runtime.getManifest().version;
const OUTDATED = 'outdated_extension';

const MENU_IMAGE = 'omera:image';
const MENU_INBOX = 'omera:dest:inbox';
const MENU_FOLDER_PREFIX = 'omera:dest:folder:';

// ---------------------------------------------------------------- context menu

/**
 * Build the context menu from the cached folder list.
 *
 * The list is cached in storage rather than fetched here: a service worker can
 * wake up with the app closed, and a menu that appears a second later is worse
 * than one built from the last list the app gave us.
 */
async function rebuildMenus() {
  const { folders, folderId } = await chrome.storage.local.get({ folders: [], folderId: null });
  await chrome.contextMenus.removeAll();
  chrome.contextMenus.create({
    id: MENU_IMAGE,
    title: 'Save image to Omera',
    contexts: ['image'],
  });

  const ordered = [...folders].sort((a, b) => {
    if (a.id === folderId) return -1;
    if (b.id === folderId) return 1;
    return a.name.localeCompare(b.name);
  });
  const label = (name, id) => (id === folderId ? `${name} ✓` : name);

  chrome.contextMenus.create({
    id: MENU_INBOX,
    parentId: MENU_IMAGE,
    title: label('Inbox', null),
    contexts: ['image'],
  });
  if (ordered.length) {
    chrome.contextMenus.create({
      id: 'omera:sep',
      parentId: MENU_IMAGE,
      type: 'separator',
      contexts: ['image'],
    });
  }
  for (const folder of ordered) {
    chrome.contextMenus.create({
      id: `${MENU_FOLDER_PREFIX}${folder.id}`,
      parentId: MENU_IMAGE,
      title: label(folder.name, folder.id),
      contexts: ['image'],
    });
  }
}

chrome.runtime.onInstalled.addListener(() => {
  void rebuildMenus();
});
chrome.runtime.onStartup.addListener(() => {
  void rebuildMenus();
});
// Waking up after a long sleep still needs a menu, and the cached list is local.
void rebuildMenus();

function destinationFor(menuItemId, stored) {
  if (menuItemId === MENU_INBOX) return null;
  if (typeof menuItemId === 'string' && menuItemId.startsWith(MENU_FOLDER_PREFIX)) {
    const id = Number(menuItemId.slice(MENU_FOLDER_PREFIX.length));
    return Number.isInteger(id) ? id : stored.folderId;
  }
  return stored.folderId;
}

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId !== MENU_IMAGE && !String(info.menuItemId).startsWith('omera:dest:')) return;
  if (info.menuItemId === MENU_IMAGE) return; // parent of a submenu never fires
  if (!tab || tab.id == null || !info.srcUrl) return;
  void captureFromMenu(tab, info, info.menuItemId);
});

// ------------------------------------------------------------------- capturing

async function captureFromMenu(tab, info, menuItemId) {
  const stored = await chrome.storage.local.get({
    token: '',
    port: DEFAULT_PORT,
    folderId: null,
    duplicate: 'reuse',
  });
  if (!stored.token) {
    await toast(tab.id, 'error', 'Omera is not paired yet. Open the Omera Capture popup and paste a pairing token.');
    return;
  }
  const folder = destinationFor(menuItemId, stored);

  // The context menu reports the image's URL, which does not always carry the
  // `srcset` selection. Resolve the element the user actually right-clicked.
  const imageUrl = (await resolveImageUrl(tab.id, info.srcUrl)) || info.srcUrl;

  const query = new URLSearchParams();
  if (folder != null) query.set('folder_id', String(folder));
  if (stored.duplicate === 'keep') query.set('duplicate', 'keep');
  const suffix = query.toString() ? `?${query}` : '';
  const port = validPort(stored.port);
  const commonHeaders = {
    Authorization: `Bearer ${stored.token}`,
    'X-Omera-Version': VERSION,
    'X-Omera-Source-Url': (tab.url || '').slice(0, 2000),
    'X-Omera-Source-Title': (tab.title || '').slice(0, 500),
  };

  // Path 1: the endpoint fetches the image.
  let refusal = null;
  try {
    const response = await fetch(`http://127.0.0.1:${port}/v1/capture/url${suffix}`, {
      method: 'POST',
      headers: { ...commonHeaders, 'Content-Type': 'application/json' },
      body: JSON.stringify({ url: imageUrl }),
    });
    const result = await readResult(response);
    if (result.ok) {
      await report(tab.id, result);
      return;
    }
    refusal = result;
    if (result.code !== 'forbidden_url') {
      // Anything other than "the endpoint will not fetch this URL" is final.
      await report(tab.id, result);
      return;
    }
  } catch {
    // Connection refused: the app is closed. Reported below.
    await toast(tab.id, 'error', 'Could not reach Omera. Is the app running and is Capture enabled in Settings?');
    return;
  }

  // Path 2: fetch the bytes through the page, then upload them.
  const dataUrl = await fetchThroughPage(tab.id, imageUrl);
  if (!dataUrl) {
    await toast(
      tab.id,
      'error',
      `Omera would not fetch this image directly (${refusal?.message || 'no reason given'}) and the page blocked it too.`,
    );
    return;
  }
  const blob = await (await fetch(dataUrl)).blob();
  if (blob.size > MAX_BYTES) {
    await toast(tab.id, 'error', 'That image is larger than Omera’s 64 MiB capture limit.');
    return;
  }
  try {
    const body = new FormData();
    body.append('file', blob, fileNameFor(imageUrl, blob.type));
    const response = await fetch(`http://127.0.0.1:${port}/v1/capture${suffix}`, {
      method: 'POST',
      headers: commonHeaders,
      body,
    });
    const result = await readResult(response);
    await report(tab.id, result, 'via the page');
  } catch {
    await toast(tab.id, 'error', 'Omera stopped responding while the image was uploading.');
  }
}

function validPort(value) {
  const port = Number(value);
  return Number.isInteger(port) && port >= 1024 && port <= 65535 ? port : DEFAULT_PORT;
}

/** Turn an endpoint answer into one toast. */
async function report(tabId, result, path) {
  if (result.code === OUTDATED) {
    await toast(
      tabId,
      'error',
      `This Omera Capture extension is outdated: Omera needs ${result.minVersion || '0.9.0'} or newer, this is ${VERSION}. Update it from Settings → Capture.`,
    );
    return;
  }
  if (!result.ok) {
    await toast(tabId, 'error', `Omera refused the capture: ${result.message}`);
    return;
  }
  if (result.duplicate) {
    const name = result.name ? `“${result.name}”` : 'That image';
    await toast(
      tabId,
      'info',
      `${name} is already in your library, so the existing item was used. To keep another copy, choose “Save another copy” in the Omera Capture popup.`,
    );
    return;
  }
  const where = path ? ` saved ${path}` : ' saved';
  await toast(tabId, 'success', `${result.name || 'Image'}${where} to Omera.`);
}

async function readResult(response) {
  let payload = null;
  try {
    payload = await response.json();
  } catch {
    // A non-JSON body means the port belongs to another program.
  }
  if (response.ok) {
    const item = payload?.items?.[0];
    return {
      ok: true,
      duplicate: payload?.duplicate === true || item?.status === 'duplicate',
      name: item?.name || '',
      message: '',
      code: '',
      minVersion: payload?.min_extension_version || '',
    };
  }
  return {
    ok: false,
    duplicate: false,
    name: '',
    message: payload?.message || `HTTP ${response.status}`,
    code: payload?.code || 'http_error',
    minVersion: payload?.min_extension_version || '',
  };
}

// ------------------------------------------------------- page-side operations

/**
 * Resolve the URL of the image the user right-clicked.
 *
 * `info.srcUrl` may be the `src` attribute while the page displayed a larger
 * candidate from `srcset` or `<picture>`. The element under the pointer knows
 * its own `currentSrc`; find it by matching the reported URL, and accept the
 * single matching candidate when the page has exactly one.
 */
async function resolveImageUrl(tabId, srcUrl) {
  try {
    const results = await chrome.scripting.executeScript({
      target: { tabId },
      func: (reported) => {
        const absolute = (value) => {
          try {
            return new URL(value, document.baseURI).href;
          } catch {
            return '';
          }
        };
        const target = absolute(reported);
        const images = [...document.images];
        const exact = images.find((image) => absolute(image.currentSrc) === target);
        if (exact?.currentSrc) return exact.currentSrc;
        const byAttribute = images.find(
          (image) =>
            absolute(image.getAttribute('src') || '') === target ||
            absolute(image.src) === target,
        );
        if (byAttribute?.currentSrc) return byAttribute.currentSrc;
        // Sources inside <picture> are not elements we can click, but the
        // chosen candidate still shows up as some image's currentSrc.
        const candidates = new Set(images.map((image) => absolute(image.currentSrc)).filter(Boolean));
        if (candidates.size === 1) return [...candidates][0];
        return '';
      },
      args: [srcUrl],
    });
    return results?.[0]?.result || '';
  } catch {
    return '';
  }
}

/**
 * Fetch the bytes in the page, so cookies, referrer policy and hotlink rules
 * are the page's own. Returns a data URL, or an empty string.
 */
async function fetchThroughPage(tabId, imageUrl) {
  try {
    const results = await chrome.scripting.executeScript({
      target: { tabId },
      func: async (url) => {
        try {
          const response = await fetch(url, {
            credentials: 'include',
            referrerPolicy: 'no-referrer-when-downgrade',
          });
          if (!response.ok) return '';
          const blob = await response.blob();
          if (blob.size > 64 * 1024 * 1024) return '';
          return await new Promise((resolve) => {
            const reader = new FileReader();
            reader.onloadend = () => resolve(typeof reader.result === 'string' ? reader.result : '');
            reader.onerror = () => resolve('');
            reader.readAsDataURL(blob);
          });
        } catch {
          return '';
        }
      },
      args: [imageUrl],
    });
    return results?.[0]?.result || '';
  } catch {
    return '';
  }
}

function fileNameFor(url, type) {
  try {
    const name = decodeURIComponent(new URL(url).pathname.split('/').pop() || '');
    if (name && /\.[a-z0-9]{2,5}$/i.test(name)) return name;
  } catch {
    // fall through to a generated name
  }
  const extension =
    type === 'image/jpeg' ? 'jpg'
    : type === 'image/webp' ? 'webp'
    : type === 'image/avif' ? 'avif'
    : type === 'image/gif' ? 'gif'
    : 'png';
  return `capture.${extension}`;
}

/** Draw the page toast; injected on demand so no content script is needed. */
async function toast(tabId, kind, text) {
  try {
    const results = await chrome.scripting.executeScript({
      target: { tabId },
      func: (message, tone) => {
        const prior = document.getElementById('omera-capture-toast');
        if (prior) prior.remove();
        const node = document.createElement('div');
        node.id = 'omera-capture-toast';
        node.setAttribute('role', tone === 'error' ? 'alert' : 'status');
        node.textContent = message;
        const palette = {
          success: { background: '#14532d', border: '#22c55e' },
          error: { background: '#4c1d1d', border: '#ef4444' },
          info: { background: '#1e293b', border: '#60a5fa' },
        };
        const colors = palette[tone] || palette.info;
        Object.assign(node.style, {
          position: 'fixed',
          zIndex: '2147483647',
          right: '20px',
          bottom: '20px',
          maxWidth: '380px',
          padding: '10px 14px',
          borderRadius: '10px',
          borderLeft: `3px solid ${colors.border}`,
          font: '13px/1.45 system-ui, -apple-system, "Segoe UI", sans-serif',
          color: '#f8fafc',
          background: colors.background,
          boxShadow: '0 8px 28px rgba(0,0,0,0.4)',
          opacity: '0',
          transition: 'opacity 150ms ease',
        });
        document.documentElement.appendChild(node);
        requestAnimationFrame(() => {
          node.style.opacity = '1';
        });
        const lifetime = tone === 'error' ? 8000 : 4500;
        setTimeout(() => {
          node.style.opacity = '0';
          setTimeout(() => node.remove(), 200);
        }, lifetime);
      },
      args: [text, kind],
    });
    if (!results) throw new Error('no result');
  } catch {
    // A restricted page (chrome://, the Web Store, a PDF viewer) refuses
    // injection; a notification keeps the action from failing silently.
    try {
      chrome.notifications.create({
        type: 'basic',
        iconUrl: 'icons/128.png',
        title: 'Omera Capture',
        message: text,
      });
    } catch {
      // Nothing left to do; the popup still shows the last state.
    }
  }
}

// ---------------------------------------------------------------- messages

chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  if (message?.type === 'omera-menus') {
    void rebuildMenus().then(() => sendResponse({ ok: true }));
    return true;
  }
  if (message?.type === 'omera-check') {
    void (async () => {
      const { token, port } = await chrome.storage.local.get({ token: '', port: DEFAULT_PORT });
      try {
        const response = await fetch(`http://127.0.0.1:${validPort(port)}/v1/health`, {
          cache: 'no-store',
        });
        const payload = await response.json();
        sendResponse({
          ok: true,
          listening: true,
          version: payload.version,
          minVersion: payload.min_extension_version,
          outdated: compareVersion(VERSION, payload.min_extension_version) < 0,
          paired: Boolean(token),
        });
      } catch {
        sendResponse({ ok: false, listening: false, paired: Boolean(token) });
      }
    })();
    return true;
  }
  return false;
});

function compareVersion(left, right) {
  const parse = (value) =>
    String(value || '0')
      .replace(/^v/, '')
      .split('.')
      .map((part) => parseInt(part, 10) || 0);
  const a = parse(left);
  const b = parse(right);
  for (let index = 0; index < Math.max(a.length, b.length); index++) {
    const difference = (a[index] || 0) - (b[index] || 0);
    if (difference !== 0) return difference;
  }
  return 0;
}
