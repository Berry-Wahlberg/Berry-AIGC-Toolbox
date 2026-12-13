/**
 * Browser-only preview bridge.
 *
 * The desktop shell talks to Rust through Tauri's IPC. This file fakes just
 * enough of that surface so the real Vue application can be mounted in a plain
 * browser for visual review of the interface layer. It is loaded only by
 * dev-preview.html and is never part of the production bundle.
 */

const listeners = new Map<string, Set<(event: { payload: unknown }) => void>>();

function emit(event: string, payload: unknown) {
  for (const handler of listeners.get(event) ?? []) handler({ payload });
}

let unlistenSeq = 0;
function listen(event: string, handler: (event: { payload: unknown }) => void) {
  const set = listeners.get(event) ?? new Set();
  set.add(handler);
  listeners.set(event, set);
  const id = ++unlistenSeq;
  (window as unknown as Record<string, unknown>).__omeraUnlisten ??= {};
  (window as unknown as Record<string, Record<string, unknown>>).__omeraUnlisten[id] = { event, handler };
  return Promise.resolve(id);
}

function unlisten(id: number) {
  const registry = (window as unknown as Record<string, Record<string, { event: string; handler: (e: { payload: unknown }) => void }>>).__omeraUnlisten;
  const entry = registry?.[id];
  if (entry) listeners.get(entry.event)?.delete(entry.handler);
  return Promise.resolve();
}

const PLATFORMS = ["AUTOMATIC1111", "ComfyUI", "NovelAI", "InvokeAI", "Fooocus"];
const CONTAINERS = ["Png", "Jpeg", "WebP"] as const;
/** The eight content hues from src/design-tokens/colors.json. Placeholder art
 *  is mixed from these and graphite so the preview never shows a colour the
 *  identity does not own. */
const PALETTE = ["#8FAE8B", "#4E9E9B", "#B25F52", "#7C93B0", "#A98BB5", "#C2A87E"];
const PROMPTS = [
  "interior of a print studio, late afternoon, dust in the light, one wall lit by a single lamp, film grain, muted teal and clay palette, 35mm, shallow depth of field",
  "portrait of a ceramicist, north window light, linen apron, hands in focus, quiet grey-green background, medium format",
  "still life of citrus and brushed brass on a paper backdrop, hard morning light, long shadows, 50mm",
  "a library reading room at dusk, warm pools of lamplight, deep graphite shadows, wide shot, architectural",
];
const MODELS = ["sdxl_base_1.0", "flux1-dev", "sd_xl_refiner", "juggernautXL_v9"];

function rng(seed: number) {
  let state = seed >>> 0;
  return () => {
    state = (state * 1664525 + 1013904223) >>> 0;
    return state / 0xffffffff;
  };
}

const random = rng(20261213);
const pick = <T,>(items: readonly T[]): T => items[Math.floor(random() * items.length)];

function makeThumb(id: number, width: number, height: number) {
  // Placeholder art in the identity's own hues: a graphite panel with two
  // content-hue forms. No gradient, no hue outside colors.json.
  const base = PALETTE[id % PALETTE.length];
  const accent = PALETTE[(id + 3) % PALETTE.length];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 100 100">
    <rect width="100" height="100" fill="#18181D"/>
    <circle cx="${20 + (id * 13) % 60}" cy="${30 + (id * 7) % 50}" r="${10 + (id % 9)}" fill="${base}" opacity="0.34"/>
    <rect x="${8 + (id % 20)}" y="${52 + (id % 14)}" width="${28 + (id % 30)}" height="${16 + (id % 20)}" rx="2" fill="${accent}" opacity="0.38"/>
  </svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

const files = Array.from({ length: 48 }, (_, index) => {
  const id = index + 1;
  const width = pick([1024, 832, 1216, 1536, 768]);
  const height = pick([1024, 1216, 832, 1024, 1152]);
  const format = pick(PLATFORMS);
  const created = Date.now() - id * 3_600_000;
  return {
    id,
    folder_id: (id % 3) + 1,
    path: `/Users/aiva/Pictures/omera/${format.toLowerCase()}/${String(id).padStart(5, "0")}_${format === "ComfyUI" ? "comfy" : "a1111"}.png`,
    size_bytes: 1_400_000 + id * 21_000,
    modified_at: created,
    container: pick(CONTAINERS),
    rating: id % 7 === 0 ? 8 : id % 5 === 0 ? 6 : null,
    is_favorite: id % 6 === 0,
    is_nsfw: false,
    stack_id: id % 11 === 0 ? `stack-${id}` : null,
    stack_order: 0,
    metadata: {
      format,
      parameters: "steps: 28, sampler: dpmpp_2m_sde, cfg: 6.5, seed: 884201357",
      raw: null,
      prompt: PROMPTS[id % PROMPTS.length],
      negative_prompt: "blurry, low contrast, watermark",
      width,
      height,
      seed: String(400000000 + id * 137),
      steps: 28,
      cfg_scale: 6.5,
      sampler: "dpmpp_2m_sde",
      model_name: MODELS[id % MODELS.length],
      model_hash: "a1b2c3",
    },
    thumb: makeThumb(id, width, height),
  };
});

const folders = [
  { id: 1, path: "/Users/aiva/Pictures/omera/comfyui", added_at: "2026-10-02T10:00:00Z", folder_type: "link" },
  { id: 2, path: "/Users/aiva/Pictures/omera/automatic1111", added_at: "2026-10-02T10:01:00Z", folder_type: "link" },
  { id: 3, path: "/Users/aiva/Pictures/omera/invokeai", added_at: "2026-10-02T10:02:00Z", folder_type: "link" },
];

const albums = [
  { id: 1, name: "Print studio", description: null, created_at: "2026-10-04T09:00:00Z" },
  { id: 2, name: "Ceramics", description: null, created_at: "2026-10-05T09:00:00Z" },
];

const tags = PALETTE.map((color, index) => ({
  id: index + 1,
  name: ["interior", "light", "grain", "portrait", "still life", "texture"][index],
  color,
  created_at: "2026-10-05T09:00:00Z",
}));

const folderCounts = { 1: 18, 2: 20, 3: 10 };
const tagCounts = { 1: 14, 2: 9, 3: 6, 4: 12, 5: 7, 6: 5 };

/** Model Manager rows. Hashes are the first eight of a synthetic SHA-256 so the
 *  dialog's mono column has the right shape; they match no real checkpoint. */
const MODEL_TITLES: Record<string, string> = {
  "4f9c1a02": "Studio Interior · SDXL",
  "8b2d6e41": "Flux Dev · base",
  "c71a3f58": "Juggernaut XL v9",
  "1e6d9b73": "Refiner · SDXL",
  "2a84cf60": "Portrait light · checkpoint",
  "7d3e5a19": "Ceramics still life · LoRA base",
};

const checkpointModels = [
  { model_name: "sdxl_base_1.0", model_hash: "4f9c1a02", count: 1264 },
  { model_name: "flux1-dev", model_hash: "8b2d6e41", count: 842 },
  { model_name: "juggernautXL_v9", model_hash: "c71a3f58", count: 512 },
  { model_name: "sd_xl_refiner", model_hash: "1e6d9b73", count: 239 },
  { model_name: "realvisxl_v40", model_hash: "2a84cf60", count: 148 },
  { model_name: "sd15_ceramics", model_hash: "7d3e5a19", count: 56 },
];

const civitaiInfo = [
  {
    hash: "4f9c1a02",
    model_id: 101055,
    model_name: "Studio Interior SDXL",
    model_type: "Checkpoint",
    version_id: 128713,
    version_name: "v1.0",
    base_model: "SDXL 1.0",
    trained_words: [],
    update_available: false,
  },
  {
    hash: "c71a3f58",
    model_id: 133005,
    model_name: "Juggernaut XL",
    model_type: "Checkpoint",
    version_id: 196432,
    version_name: "v9 + RunDiffusion Photo",
    base_model: "SDXL 1.0",
    trained_words: [],
    update_available: true,
    latest_version_id: 210988,
    latest_version_name: "v9.1",
  },
];

/** ?view=grid|masonry|table, preview-only, same reason as ?theme. */
function previewView(): string {
  const requested = new URLSearchParams(location.search).get("view");
  return requested === "grid" || requested === "masonry" || requested === "table"
    ? requested
    : CONFIG.default_view;
}

const CONFIG = {
  config_revision: 1,
  legacy_migration_complete: true,
  locale: "en",
  auto_scan: false,
  startup_scan_interval_minutes: 360,
  theme: "system",
  blur_nsfw: true,
  show_card_badges: true,
  default_view: "grid",
  table_columns: [],
  thumbnail_max_edge: 384,
  thumbnail_cache_budget_mb: 2048,
  similarity_limit: 50,
  auto_check_update: false,
  silent_install: false,
  has_completed_onboarding: true,
  has_completed_omera_setup: true,
  auto_stack: false,
  stack_similarity_threshold: 0.85,
  stack_time_window_minutes: 180,
  allow_multiple_open_stacks: false,
  suppressed_warnings: [],
  comfyui_url: "http://127.0.0.1:8188",
  webui_url: "http://127.0.0.1:7860",
  storage_backend: "sqlite",
  remote_connection_url: "",
  client_identifier: "preview",
  root_mappings: {},
  cloud_backup: {},
  allow_override_existing_prompt: false,
  capture_enabled: false,
  capture_port: 8765,
};

const storagePanels = {
  data_dir: "/Users/aiva/Library/Application Support/com.berryuiki.omera",
  config_file: "/Users/aiva/Library/Application Support/com.berryuiki.omera/config.json",
  database_file: "/Users/aiva/Library/Application Support/com.berryuiki.omera/omera.db",
  thumbnails_dir: "/Users/aiva/Library/Application Support/com.berryuiki.omera/thumbnails",
  models_dir: "/Users/aiva/Library/Application Support/com.berryuiki.omera/models",
  updates_dir: "/Users/aiva/Library/Application Support/com.berryuiki.omera/updates",
};

function page(criteria: Record<string, unknown> = {}) {
  const offset = Number(criteria.offset ?? 0);
  const limit = Number(criteria.limit ?? 200);
  const items = files.slice(offset, offset + limit);
  return { items, total: files.length, offset, has_more: offset + items.length < files.length };
}

const handlers: Record<string, (args?: Record<string, unknown>) => unknown> = {
  get_app_info: () => ({ app_version: "1.0.0", schema_version: 42, database_path: storagePanels.database_file }),
  // A preview-only knob so the screenshot script can shoot each theme without
  // a settings round-trip: ?theme=light or ?theme=midnight in the page URL.
  get_app_config: () => {
    const requested = new URLSearchParams(location.search).get("theme");
    const theme = requested === "light" || requested === "midnight" || requested === "graphite"
      ? requested
      : CONFIG.theme;
    return { ...CONFIG, theme, default_view: previewView() };
  },
  save_app_config: (args) => ({ ...CONFIG, ...(args?.config as object) }),
  get_storage_paths: () => storagePanels,
  get_legacy_migration_status: () => ({ stage: "none" }),
  list_folders: () => folders,
  get_sidebar_counts: () => ({ inbox: 4, folders: folderCounts, tags: tagCounts }),
  get_library_counts: () => ({
    total: files.length,
    folders: folderCounts,
    favorites: files.filter((file) => file.is_favorite).length,
    nsfw: 0,
  }),
  list_albums: () => albums,
  get_album_counts: () => ({ 1: 12, 2: 8 }),
  list_tags: () => tags,
  get_tag_counts: () => tagCounts,
  list_smart_folders: () => [
    { id: 1, name: "Wide shots", query: "aspect:wide", created_at: "2026-10-06T09:00:00Z" },
  ],
  smart_folder_counts: () => [{ id: 1, count: 16, error: null }],
  list_distinct_models: () => MODELS,
  list_distinct_samplers: () => ["dpmpp_2m_sde", "euler_a", "dpmpp_3m_sde"],
  // Model Manager: enough rows for the identity screenshot of that dialog.
  get_checkpoint_models: () => checkpointModels,
  list_model_cache: () => checkpointModels.map((model) => ({
    hash: model.model_hash,
    name: model.model_name,
    title: MODEL_TITLES[model.model_hash] ?? null,
    sha256: null,
  })),
  list_civitai_cache: () => civitaiInfo,
  fetch_civitai_preview: () => null,
  search_files_page: (args) => page(args?.criteria as Record<string, unknown>),
  search_files_cursor_page: (args) => {
    const result = page(args?.criteria as Record<string, unknown>);
    return { items: result.items, total: result.total, has_more: result.has_more, next_cursor: null, prev_cursor: null };
  },
  get_filtered_stack_members: () => [],
  list_filtered_stacks: () => [],
  get_stack_members: () => [],
  get_file_details: (args) => files.find((file) => file.id === Number(args?.fileId ?? args?.file_id)) ?? null,
  get_thumbnail_progress: () => ({ current: 0, total: 0, active: false }),
  thumbnail_progress: () => ({ current: 0, total: 0, active: false }),
  get_file_embedding_models: () => [],
  process_pipeline_cleanups: () => null,
  // Thumbnails: return the file's own path and let convertFileSrc resolve it
  // to the SVG placeholder registered below.
  get_or_create_thumbnail: (args) =>
    (args?.request as { filePath?: string } | undefined)?.filePath ?? "",
  batch_generate_thumbnails: (args) => ({
    generated: ((args?.items as unknown[] | undefined) ?? []).length,
    canceled: 0,
  }),
  get_thumbnail_cache_stats: () => ({
    total_bytes: 0,
    file_count: 0,
    cache_dir: storagePanels.thumbnails_dir,
    budget_bytes: 2048 * 1024 * 1024,
  }),
  get_thumbnail_queue_diagnostics: () => ({
    queued: 0, running: 0, completed: 0, canceled: 0, failed: 0,
    reused_tier_hits: 0, manifest_hits: 0, active_generation: 0,
  }),
  clear_thumbnail_cache: () => 0,
};

const FALLBACK: Record<string, unknown> = {
  list_: [],
  get_: null,
  count: 0,
  status: { stage: "none" },
};

function call(command: string, args?: Record<string, unknown>) {
  const handler = handlers[command];
  if (handler) return Promise.resolve(handler(args));
  for (const [prefix, value] of Object.entries(FALLBACK)) {
    if (command.includes(prefix)) return Promise.resolve(typeof value === "object" && value ? structuredClone(value) : value);
  }
  console.warn("[preview bridge] unhandled command:", command);
  return Promise.resolve(null);
}

const fileByPath = new Map(files.map((file) => [file.path, file]));

const internals = {
  invoke: call,
  transformCallback: (callback: (payload: unknown) => void) => {
    const id = ++unlistenSeq;
    (window as unknown as Record<string, (payload: unknown) => void>)[`_${id}`] = callback;
    return id;
  },
  unregisterCallback: (id: number) => {
    delete (window as unknown as Record<string, unknown>)[`_${id}`];
  },
  convertFileSrc: (path: string) => {
    const file = fileByPath.get(path);
    if (file) return file.thumb;
    // Thumbnail-tier outputs are keyed by a cache path; show the first file's
    // placeholder rather than a broken image.
    return files[0]?.thumb ?? "";
  },
  metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  ipc: {},
};

(window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = internals;
(window as unknown as Record<string, unknown>).__TAURI_EVENT_PLUGIN_INTERNALS__ = {
  unregisterListener: (event: string, id: number) => unlisten(id).then(() => undefined),
};

// The window API is a separate module; give it a working shell so the titlebar
// can render and its controls are inert.
const noop = () => Promise.resolve();
const fakeWindow = {
  label: "main",
  isMaximized: () => Promise.resolve(false),
  minimize: noop,
  toggleMaximize: noop,
  close: noop,
  setDecorations: noop,
  onResized: () => Promise.resolve(() => {}),
  onCloseRequested: () => Promise.resolve(() => {}),
  listen: () => Promise.resolve(() => {}),
  startDragging: noop,
  startResizeDragging: noop,
};
(window as unknown as Record<string, unknown>).__TAURI_WINDOW__ = fakeWindow;

(window as unknown as Record<string, unknown>).__OMERA_PREVIEW__ = true;
