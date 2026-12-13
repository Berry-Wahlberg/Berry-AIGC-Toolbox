// Popup: pairing, port, destination and duplicate policy.
//
// The destination list comes from the local app so it mirrors the library, and
// is cached in storage so the context menu can be built even while Omera is
// closed. When the app is unreachable the cached list stays usable.

const DEFAULT_PORT = 8724;

const elements = {
  state: document.getElementById('state'),
  stateText: document.getElementById('state-text'),
  subtitle: document.getElementById('state-subtitle'),
  token: document.getElementById('token'),
  port: document.getElementById('port'),
  destination: document.getElementById('destination'),
  destinationHint: document.getElementById('destination-hint'),
  duplicate: document.getElementById('duplicate'),
  save: document.getElementById('save'),
  result: document.getElementById('result'),
  version: document.getElementById('version'),
  install: document.getElementById('install'),
};

elements.version.textContent = `v${chrome.runtime.getManifest().version}`;

function setState(kind, text, subtitle) {
  elements.state.dataset.kind = kind;
  elements.stateText.textContent = text;
  if (subtitle) elements.subtitle.textContent = subtitle;
}

function say(text, isError = false) {
  elements.result.textContent = text;
  elements.result.dataset.error = isError ? 'true' : 'false';
}

function port() {
  const value = Number(elements.port.value);
  return Number.isInteger(value) && value >= 1024 && value <= 65535 ? value : DEFAULT_PORT;
}

async function stored() {
  return chrome.storage.local.get({
    token: '',
    port: DEFAULT_PORT,
    folderId: null,
    folderName: '',
    folders: [],
    duplicate: 'reuse',
  });
}

/** Probe /v1/capture with an empty body: 400 means the token was accepted. */
async function probe() {
  const { token } = await stored();
  try {
    const response = await fetch(`http://127.0.0.1:${port()}/v1/capture`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token}`,
        'X-Omera-Version': chrome.runtime.getManifest().version,
      },
      body: new FormData(),
    });
    let payload = null;
    try {
      payload = await response.json();
    } catch {
      // No JSON body: the port belongs to another program.
    }
    return { response, payload };
  } catch {
    return null;
  }
}

async function check() {
  setState('checking', 'Connecting…', 'Checking the local app…');
  let health = null;
  try {
    const response = await fetch(`http://127.0.0.1:${port()}/v1/health`, { cache: 'no-store' });
    if (response.ok) health = await response.json();
  } catch {
    // App closed, or capture disabled; both are reported below.
  }
  if (!health) {
    setState(
      'offline',
      'Omera is not reachable',
      'Start Omera and turn on Capture in Settings → Capture.',
    );
    return;
  }
  const { token } = await stored();
  if (!token) {
    setState('unpaired', 'Not paired yet', 'Paste a pairing token below to start saving.');
    return;
  }
  const result = await probe();
  if (!result) {
    setState('offline', 'Omera stopped responding', 'Turn on Capture in Settings → Capture.');
    return;
  }
  if (result.response.status === 426) {
    const minimum = result.payload?.min_extension_version || '0.9.0';
    setState(
      'outdated',
      'Extension outdated',
      `Omera needs version ${minimum} or newer; this is ${chrome.runtime.getManifest().version}.`,
    );
    return;
  }
  if (result.response.status === 401) {
    setState(
      'unpaired',
      'Pairing token rejected',
      'That token is wrong or was revoked. Create a new one in Omera and paste it below.',
    );
    return;
  }
  if (result.response.ok || result.response.status === 400) {
    const address = health.min_extension_version
      ? `Omera is listening on 127.0.0.1:${port()} · protocol v${health.version}`
      : `Omera is listening on 127.0.0.1:${port()}.`;
    setState('ready', 'Connected', address);
    return;
  }
  setState('unpaired', 'Pairing could not be verified', result.payload?.message || 'Try again.');
}

/** Populate the destination select from the app, falling back to the cache. */
async function loadDestinations() {
  const saved = await stored();
  let folders = [];
  let live = false;
  try {
    const response = await fetch(`http://127.0.0.1:${port()}/v1/folders`, { cache: 'no-store' });
    if (response.ok) {
      const payload = await response.json();
      folders = Array.isArray(payload?.folders) ? payload.folders : [];
      live = true;
    }
  } catch {
    // App closed; the cached list below is still useful.
  }
  if (!live) folders = Array.isArray(saved.folders) ? saved.folders : [];
  if (live) await chrome.storage.local.set({ folders });

  const select = elements.destination;
  select.innerHTML = '';
  const inbox = document.createElement('option');
  inbox.value = '';
  inbox.textContent = 'Inbox';
  select.appendChild(inbox);
  for (const folder of folders) {
    const option = document.createElement('option');
    option.value = String(folder.id);
    option.textContent = folder.name;
    select.appendChild(option);
  }
  if (saved.folderId != null) {
    const known = [...select.options].some((option) => option.value === String(saved.folderId));
    if (!known && saved.folderName) {
      const option = document.createElement('option');
      option.value = String(saved.folderId);
      option.textContent = saved.folderName;
      select.appendChild(option);
    }
    select.value = String(saved.folderId);
  }
  elements.destinationHint.textContent = live
    ? 'Right-click an image on any page to send it here. The Inbox holds captures until you file them.'
    : 'Omera is closed, so this list may be out of date. Captures still go to the saved destination.';
}

elements.save.addEventListener('click', async () => {
  const option = elements.destination.selectedOptions[0];
  await chrome.storage.local.set({
    token: elements.token.value.trim(),
    port: port(),
    folderId: elements.destination.value === '' ? null : Number(elements.destination.value),
    folderName: elements.destination.value === '' ? '' : option?.textContent || '',
    duplicate: elements.duplicate.value === 'keep' ? 'keep' : 'reuse',
  });
  await chrome.runtime.sendMessage({ type: 'omera-menus' }).catch(() => {});
  say('Saved.');
  await check();
});

elements.port.addEventListener('change', () => {
  elements.port.value = String(port());
  void loadDestinations().then(check);
});

elements.token.addEventListener('change', () => {
  void check();
});

elements.install?.addEventListener('click', () => {
  chrome.tabs.create({ url: 'https://github.com/BerryUIKI/Omera#readme' });
});

(async () => {
  const saved = await stored();
  elements.token.value = saved.token;
  elements.port.value = String(saved.port);
  elements.duplicate.value = saved.duplicate === 'keep' ? 'keep' : 'reuse';
  await check();
  await loadDestinations();
})();
