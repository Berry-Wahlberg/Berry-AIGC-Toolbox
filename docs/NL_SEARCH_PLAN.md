# Natural-language search plan

Status: design approved for implementation. Scope is SigLIP 2 text-to-image
retrieval only. OCR, face recognition, VLM re-ranking and a second auxiliary
vector are explicitly out of scope and are not prerequisites for this plan.

## 1. Decision

One main recall path: **SigLIP 2 Base/16@224, int8 ONNX**, downloaded in the
application, scoped by the active navigation/filter context, and paginated.
The existing CLIP-family models stay supported and selectable; the model layer
becomes configuration-driven instead of hardcoding CLIP's shapes.

Rationale:

- SigLIP 2 is multilingual (109 languages, Gemma tokenizer), so one model serves
  every shipped locale, including Chinese and Japanese queries.
- Its retrieval quality is above the first-generation SigLIP/CLIP at the same
  size: COCO/Flickr R@1 73.6/80.7 for B/16@224, against 70.7/77.9 for SigLIP.
- The named alternatives (AnimeCLIP, TextCLIP, CharacterCLIP, E5-CLIP) have no
  usable, licensed, ONNX-distributable checkpoint for this purpose; see §9.

## 2. Verified facts driving the implementation

Sources: arXiv:2502.14786, the `google/siglip2-base-patch16-224` model card, and
`onnx-community/siglip2-base-patch16-224-ONNX` (Apache 2.0, verified).

| Property | Value | Consequence |
|---|---|---|
| Text length | 64 tokens | Current tokenizer pads to 77; must read the length from the model config |
| Tokenizer | Gemma SentencePiece, 256k vocabulary | `tokenizers` already loads `tokenizer.json`; no new dependency |
| Text casing | Lower-cased before tokenization | Apply at encode time for SigLIP 2 |
| Pooling | MAP (attention pooling) | Use `pooler_output` / the model's projected embedding output, not mean pooling |
| Preprocessing | mean/std 0.5, rescale 1/255, resize 224×224, bilinear | Current CLIP preprocessing (0.481/0.458/0.408) is wrong for SigLIP 2 |
| Vision input | `pixel_values` only | No pixel mask |
| Text input | `input_ids` only | Current `encode_text` requires two inputs; must become model-driven |
| ONNX size | vision 94.6 MB int8, text 283.4 MB int8 | ~380 MB download, comparable to the WD14 tagger |

The ONNX graphs expose `last_hidden_state` and `pooler_output`. The plan reads
the embedding dimension from the loaded graph's output shape and stores it with
the model record rather than assuming 512.

## 3. Current gaps this plan closes

1. `search_by_text_prompt` accepts only `prompt` and `limit`
   (`src-tauri/src/commands.rs`). Semantic search ignores the active folder,
   album, tag, Inbox, favorite and NSFW scope, and widens to the whole library.
2. Semantic results are capped at `similarity_limit` (default 50). `loadMoreFiles`
   returns early in semantic mode, and `galleryTotal` is set to the page length,
   not the match count.
3. `upsert_file` updates `modified_at`, `size_bytes` and `metadata` without
   invalidating stored embeddings, so transformed or replaced files keep stale
   vectors.
4. `get_unindexed_files` selects only `png`/`jpg`/`webp`, while
   `get_embedding_index_stats` counts every row in `files`; progress can never
   reach 100% on a library containing video or AVIF.
5. `ClipEngine` hardcodes `image_size = 224`, `embedding_dim = 512` and the
   tokenizer's `max_length = 77`, and applies CLIP normalization unconditionally.
6. No model download path exists; users must find and place three files by hand.

## 4. Work packages

Each package is a separate commit/PR, in order.

### P0 — Scope, pagination and invalidation (model-agnostic)

Ships against the existing CLIP models and is required before any new model is
worth adding.

- `Database::search_similar_files` gains an optional `scope: &SearchCriteria`.
  The scope is compiled with the existing `build_search_filter_conditions` and
  applied as an `id IN (SELECT id FROM files WHERE …)` predicate, so semantic
  ranking never sees rows outside the active context.
- `search_by_text_prompt` takes `context: SearchCriteria`, `limit` and `offset`,
  and returns `SimilarFilePage { items, total, has_more, offset }` instead of a
  bare vector. `total` is the number of candidates inside the scope that have an
  embedding; `has_more` is derived from that and the requested offset+limit.
- Deep paging is bounded: the command computes the top `offset + limit` matches
  in memory (the current O(N) scan already does this) and refuses offsets beyond
  a documented cap (`SEMANTIC_MAX_RESULTS`, initially 2,000) with a clear error
  instead of silently scanning unbounded.
- `App.vue` passes `currentPagedCriteria(0)` as the semantic context and lets
  `loadMoreFiles` continue semantic pages. `galleryTotal` shows the real total.
- Embedding invalidation: append migration v22 with a trigger that deletes the
  file's embedding rows when `modified_at` or `size_bytes` changes on `files`.
  Embeddings are a derived cache, so dropping and recomputing is always correct.
  The existing `get_unindexed_files` then re-queues the file automatically.
- Index statistics use the same container predicate as `get_unindexed_files`
  (extracted into one shared SQL fragment/constant).

Acceptance: a semantic query inside a folder/album/tag/Inbox returns only rows
inside that scope; the result count is exact; scrolling loads further pages;
re-indexing a transformed file produces a new vector and no stale match.

### P1 — Model abstraction

- Introduce `EmbeddingModelSpec` in `omera-clip`, loaded from the model
  directory's config files (`config.json`, `preprocessor_config.json`,
  `tokenizer_config.json`), carrying: architecture (`clip` | `siglip2`),
  image size, mean/std, resample, tokenizer file and max length, input names,
  embedding dimension and lower-case flag.
- `ClipEngine` uses the spec instead of the hardcoded constants. Both
  architectures remain loadable; the spec decides preprocessing and input
  plumbing.
- `model_id` comes from a stable field (a manifest id when downloaded, the
  directory name otherwise), never from a path that the user can rename.
- Add unit tests for preprocessing (shape, mean/std branch) and tokenizer
  padding/length using small synthetic configs; no ONNX inference in CI.

#### Verified graph layout (decides the plumbing)

The published ONNX exports do not have the same shape:

| Repo | File | Inputs | Outputs |
|---|---|---|---|
| `onnx-community/siglip2-base-patch16-224-ONNX` | `vision_model.onnx` | `pixel_values` | `last_hidden_state`, `pooler_output` |
| same | `text_model.onnx` | `input_ids` | `last_hidden_state`, `pooler_output` |
| same | `model.onnx` (combined) | `pixel_values`, `input_ids` | `image_embeds`, `text_embeds`, `logits_per_image`, `logits_per_text` |

The split towers expose the **tower** output, not the projected embedding.
`SiglipModel` applies `visual_projection` / `text_projection` on top of
`pooler_output`, and the combined graph folds that in. Consequences:

- Embedding dimension cannot be read from the split tower's output shape; it is
  the projection width (768 for Base), not the tower hidden size.
- The first implementation therefore uses the **combined int8 graph** for text
  encoding and image embedding, which keeps the projection inside ONNX and needs
  no hand-rolled matrix multiply. The combined int8 graph is 378 MB.
- Loading the split towers without a projection is only correct for cosine
  ranking if both sides are projected consistently; do not mix split towers with
  combined embeddings.
- The current `ClipEngine` selects `visual.onnx` / `textual.onnx` candidates, so
  the SigLIP 2 loader adds `model.onnx` as an accepted single-graph layout and
  marks the spec as `combined`. First-generation CLIP directories keep the
  two-tower path unchanged.

This is a plumbing detail, not a quality trade-off: the same weights are used,
just in the export that includes the projection.

### P2 — In-app model download

- New command `download_clip_model(modelId)`, modelled on
  `download_tagger_model`: streamed download with progress events, cooperative
  cancel, SHA-256 verification, `.download_tmp` staging and atomic rename.
- Ship a small static manifest of vetted models (SigLIP 2 Base/16@224 int8 as
  the default; the existing first-generation CLIP entry only if a licensed
  source is available). Each entry lists file URLs, sizes and checksums.
- Downloads land in `<AppData>/models/clip/<model_id>/` so the existing
  directory scanner keeps working.
- `ClipManagerModal` shows the manifest, download state and progress, and
  refreshes the index status after a model becomes available.
- IPC inventory and `docs/API_CONTRACTS.md` are updated; strings go into all
  seven locales.

### P3 — Defaults, documentation and verification

- New installs default to the SigLIP 2 entry; existing installs keep their
  current model until they switch, and the UI states that changing the model
  requires re-indexing.
- Update `docs/API_CONTRACTS.md`, `docs/ARCHITECTURE.md`, `docs/PERFORMANCE.md`
  and the search/semantic wiki pages (en and zh-CN at minimum).
- Add a semantic-search benchmark to `crates/omera-scan/benches/large_library.rs`
  or a sibling bench: indexed library size, p50/p95 query latency, and memory
  for the chosen model, so the "bounded top-k before vector indexes" decision in
  `docs/STORAGE_EVOLUTION.md` is backed by numbers.

#### Measured baseline

`cargo bench -p omera-scan --bench semantic_search` (deterministic 768-dim
vectors, exact scan). Full figures: [benchmarks/SEMANTIC_SEARCH_BASELINE.md](benchmarks/SEMANTIC_SEARCH_BASELINE.md).

| Indexed files | Unscoped top-50 p50 | Empty-scope p50 |
|---:|---:|---:|
| 1,000 | 1.0 ms | 3.8 µs |
| 10,000 | 10.2 ms | 3.8 µs |
| 50,000 | 51.3 ms | 4.0 µs |

Conclusion: exact scan is acceptable up to ~50k; the shared database mutex,
not the distance loop, is the constraint. A vector index stays deferred until
a measured library exceeds ~50 ms p95 on the reference machine.

## 5. Schema changes

- v22: trigger deleting `file_embeddings` rows on file revision change.
  Append-only; no existing migration is touched.
- No new columns are required for this plan. A tag `origin` column (user vs.
  auto-tagged) is deliberately not part of it.

## 6. IPC changes

| Command | Change |
|---|---|
| `search_by_text_prompt` | Adds `context: SearchCriteria` and `offset`; returns `SimilarFilePage` |
| `download_clip_model` | New |
| `cancel_clip_model_download` | New |
| `list_clip_models` | Reports manifest entries, installed state and checksum state |

Run `node scripts/generate-ipc-reference.mjs` and update the TypeScript DTOs in
`src/types.ts` for each change.

## 7. Non-goals

- OCR (PaddleOCR/Tesseract/EasyOCR) — separate follow-up; PaddleOCR weights carry
  a non-Apache license that must be cleared before any distribution.
- Face detection/recognition — InsightFace weights are non-commercial; if this is
  ever added, use OpenCV Zoo YuNet + SFace (Apache 2.0) instead.
- VLM re-ranking (Qwen-VL family) — explicit user-triggered top-N only, if ever.
- Second auxiliary vector (anime/character models) — no licensed ONNX candidate.
- LoRA fine-tuning — a community capability, not a SigLIP 2 feature.
- Vector indexes (HNSW/FAISS) — only after P3 measurements justify them.

## 8. Verification

Before handing off each package:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm run build
pnpm run test:stack
node scripts/generate-ipc-reference.mjs --check
```

Manual checks: semantic search inside a folder, an album, a tag and the Inbox;
scrolling past the first page; switching models and re-indexing; transforming a
file and confirming its old vector no longer matches; cancellation of a model
download.

## 9. Rejected candidates

| Candidate | Why not |
|---|---|
| AnimeCLIP / Danbooru CLIP | No maintained, licensed, ONNX-distributable checkpoint; only unlicensed personal uploads |
| TextCLIP | The paper is text-guided face generation, not retrieval; in-image text belongs to OCR |
| CharacterCLIP | No corresponding paper or model found |
| E5-CLIP / Multilingual-CLIP | Multilingual text encoder bolted onto a first-generation CLIP vision tower; strictly weaker than SigLIP 2 and adds a second index space |
| InsightFace (SCRFD + ArcFace) | Model weights are non-commercial research only |
| EasyOCR | PyTorch runtime, unsuitable for the Tauri/Rust desktop bundle |
