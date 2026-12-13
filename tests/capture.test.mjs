import assert from 'node:assert/strict';
import test from 'node:test';
import {
  clipboardImage,
  droppedFilePath,
  fileToBase64,
  isInternalGalleryDrag,
  isTextEntry,
  pastedImageName,
  readRememberedDestination,
  shouldCapturePaste,
  writeRememberedDestination,
} from '../src/utils/capture.ts';

function fakeClipboard(files) {
  return Array.from(files).map((file) => ({
    kind: 'file',
    type: file.type,
    getAsFile: () => file,
  }));
}

function fakeElement(tokens) {
  // Mirrors how `closest` matches a compound selector: any listed token that
  // appears in the selector text counts as a match for this fake node.
  return {
    closest: (selector) =>
      tokens.some((token) => selector.includes(token))
        ? { getAttribute: () => 'true' }
        : null,
  };
}

const idle = { defaultPrevented: false, dialogOpen: false, hasFiles: true };

test('an image pasted with the gallery focused becomes a capture', () => {
  assert.equal(
    shouldCapturePaste({ ...idle, target: null, activeElement: null }),
    true,
  );
});

test('paste is left alone in the search bar, a textarea and the prompt editor', () => {
  for (const selector of ['input', 'textarea', '[contenteditable="true"]']) {
    assert.equal(
      isTextEntry(fakeElement([selector])),
      true,
      `expected ${selector} to count as text entry`,
    );
    assert.equal(
      shouldCapturePaste({
        ...idle,
        target: fakeElement([selector]),
        activeElement: null,
      }),
      false,
    );
    // Focus can sit on the element while the event target bubbles from a child.
    assert.equal(
      shouldCapturePaste({
        ...idle,
        target: null,
        activeElement: fakeElement([selector]),
      }),
      false,
    );
  }
});

test('a select and an ARIA textbox are also text entry', () => {
  assert.equal(isTextEntry(fakeElement(['select'])), true);
  assert.equal(isTextEntry(fakeElement(['[role="textbox"]'])), true);
  assert.equal(isTextEntry(null), false);
  assert.equal(isTextEntry(fakeElement([])), false);
});

test('paste does not capture while a dialog is open or after another handler consumed it', () => {
  assert.equal(shouldCapturePaste({ ...idle, dialogOpen: true, target: null, activeElement: null }), false);
  assert.equal(
    shouldCapturePaste({ ...idle, defaultPrevented: true, target: null, activeElement: null }),
    false,
  );
});

test('a text paste is never turned into a file', () => {
  assert.equal(
    shouldCapturePaste({ ...idle, hasFiles: false, target: null, activeElement: null }),
    false,
  );
  assert.equal(clipboardImage(fakeClipboard([{ type: 'text/plain', kind: 'string' }])), null);
  assert.equal(clipboardImage(null), null);
  assert.equal(clipboardImage([]), null);
});

test('the first image on the clipboard wins, ignoring text entries', () => {
  const image = { type: 'image/png' };
  const items = [
    { kind: 'string', type: 'text/plain', getAsFile: () => null },
    { kind: 'file', type: 'image/png', getAsFile: () => image },
  ];
  assert.equal(clipboardImage(items), image);
});

test('internal gallery drags are not treated as OS file drops', () => {
  assert.equal(isInternalGalleryDrag({ dataTransfer: { types: ['application/json'] } }), true);
  assert.equal(isInternalGalleryDrag({ dataTransfer: { types: ['Files'] } }), false);
  assert.equal(isInternalGalleryDrag({ dataTransfer: null }), false);
});

test('a dropped file without a path is skipped rather than guessed', () => {
  assert.equal(droppedFilePath({ path: '/Users/me/a.png' }), '/Users/me/a.png');
  assert.equal(droppedFilePath({ path: '' }), null);
  assert.equal(droppedFilePath({}), null);
});

test('pasted images get a readable, unique name with the right extension', () => {
  const date = new Date('2026-02-03T04:05:06Z');
  assert.equal(pastedImageName('image/jpeg', date), 'pasted-20260203T040506Z.jpg');
  assert.equal(pastedImageName('image/webp', date), 'pasted-20260203T040506Z.webp');
  assert.equal(pastedImageName('image/png', date), 'pasted-20260203T040506Z.png');
  assert.equal(pastedImageName('application/octet-stream', date), 'pasted-20260203T040506Z.png');
});

test('base64 round-trips binary bytes', async () => {
  const bytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x00, 0xff]);
  const encoded = await fileToBase64({
    arrayBuffer: async () => bytes.buffer.slice(0),
  });
  assert.equal(Buffer.from(encoded, 'base64').toString('hex'), '89504e4700ff');
});

test('the remembered destination survives a round trip and rejects junk', () => {
  const store = new Map();
  const storage = {
    getItem: (key) => (store.has(key) ? store.get(key) : null),
    setItem: (key, value) => store.set(key, value),
  };
  assert.equal(readRememberedDestination(storage), null);
  writeRememberedDestination(storage, 12);
  assert.equal(readRememberedDestination(storage), 12);
  writeRememberedDestination(storage, null);
  assert.equal(readRememberedDestination(storage), null);
  store.set('omera_capture_destination_folder', 'not-a-number');
  assert.equal(readRememberedDestination(storage), null);
  store.set('omera_capture_destination_folder', '-3');
  assert.equal(readRememberedDestination(storage), null);
});
