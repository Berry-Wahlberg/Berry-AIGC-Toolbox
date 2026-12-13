/**
 * Clipboard and drag-and-drop capture helpers.
 *
 * The rules that matter live here rather than in `App.vue` so the Node tests
 * can assert them directly:
 *
 * - a paste only becomes a file when no text field, dialog or contenteditable
 *   element has focus, so typing in the search bar or prompt editor is never
 *   hijacked;
 * - a drop only counts when it carries files, not an internal gallery drag;
 * - empty or unreadable drops are not turned into import requests.
 */

/** Whether a paste should import an image instead of pasting text. */
export function shouldCapturePaste(event: {
  defaultPrevented: boolean;
  target: EventTarget | null;
  activeElement: Element | null;
  dialogOpen: boolean;
  hasFiles: boolean;
}): boolean {
  if (event.defaultPrevented) return false;
  if (event.dialogOpen) return false;
  if (isTextEntry(event.target) || isTextEntry(event.activeElement)) return false;
  return event.hasFiles;
}

/**
 * Whether an element is a text entry surface where the user is typing.
 *
 * Covers inputs, textareas, selects, contenteditable hosts and ARIA textboxes,
 * which is what the search bar, the rename field and the prompt editor use.
 */
export function isTextEntry(element: EventTarget | Element | null): boolean {
  if (!element || typeof (element as Element).closest !== "function") return false;
  const node = element as Element;
  if (node.closest('input, textarea, select, [contenteditable="true"], [contenteditable=""], [role="textbox"]')) {
    return true;
  }
  // contenteditable is inherited: a focused child of a rich editor matches
  // through `closest` above only when it is itself editable, so also check the
  // computed editability of the closest ancestor.
  const editable = node.closest('[contenteditable]');
  return editable != null && editable.getAttribute("contenteditable") !== "false";
}

/** Files carried by a drop, ignoring internal gallery drags. */
export function droppedFiles(event: {
  dataTransfer: { files?: ArrayLike<File> | null; types?: ArrayLike<string> | null } | null;
}): File[] {
  const transfer = event.dataTransfer;
  if (!transfer) return [];
  const files = transfer.files ? Array.from(transfer.files) : [];
  if (files.length > 0) return files;
  // Some platforms deliver paths only through `text/uri-list`; those are not
  // File objects, so App.vue handles them separately.
  return [];
}

/**
 * The absolute path of a dropped file.
 *
 * Tauri exposes `path` on `File` objects when the drop lands on the webview;
 * without it the file cannot be imported, so it is skipped rather than guessed.
 */
export function droppedFilePath(file: File): string | null {
  const path = (file as File & { path?: unknown }).path;
  return typeof path === "string" && path.length > 0 ? path : null;
}

/** Whether a drag carries the app's own gallery payload. */
export function isInternalGalleryDrag(event: { dataTransfer: DataTransfer | null }): boolean {
  return event.dataTransfer?.types?.includes("application/json") ?? false;
}

/**
 * The bytes of the first image on the clipboard, or `null`.
 *
 * Text pastes return `null` so the browser keeps its normal paste behaviour.
 */
export function clipboardImage(items: ArrayLike<DataTransferItem> | null | undefined): File | null {
  if (!items) return null;
  for (let index = 0; index < items.length; index++) {
    const item = items[index];
    if (item.kind === "file" && item.type.startsWith("image/")) {
      const file = item.getAsFile();
      if (file) return file;
    }
  }
  return null;
}

/** Read a file into a base64 payload the IPC bridge can carry. */
export async function fileToBase64(file: Blob): Promise<string> {
  const buffer = await file.arrayBuffer();
  const bytes = new Uint8Array(buffer);
  let binary = "";
  const chunk = 0x8000;
  for (let offset = 0; offset < bytes.length; offset += chunk) {
    binary += String.fromCharCode(...bytes.subarray(offset, offset + chunk));
  }
  return btoa(binary);
}

/** A stable, safe file name for a pasted image. */
export function pastedImageName(type: string, now: Date = new Date()): string {
  const extension = type === "image/jpeg" ? "jpg"
    : type === "image/webp" ? "webp"
    : type === "image/avif" ? "avif"
    : type === "image/gif" ? "gif"
    : "png";
  const stamp = now.toISOString().replace(/[-:]/g, "").replace(/\.\d+Z$/, "Z");
  return `pasted-${stamp}.${extension}`;
}

/**
 * Remember the destination a user picks, so the next drop defaults to it.
 *
 * Stored as a plain string because `localStorage` holds no typed values; a
 * missing or malformed value falls back to the Inbox (`null`).
 */
export const CAPTURE_DESTINATION_KEY = "omera_capture_destination_folder";

export function readRememberedDestination(storage: Pick<Storage, "getItem">): number | null {
  const raw = storage.getItem(CAPTURE_DESTINATION_KEY);
  if (raw == null || raw === "") return null;
  const value = Number(raw);
  return Number.isSafeInteger(value) && value > 0 ? value : null;
}

export function writeRememberedDestination(
  storage: Pick<Storage, "setItem">,
  folderId: number | null,
): void {
  if (folderId == null) storage.setItem(CAPTURE_DESTINATION_KEY, "");
  else storage.setItem(CAPTURE_DESTINATION_KEY, String(folderId));
}
