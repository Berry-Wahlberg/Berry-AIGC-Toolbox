# Semantic search baseline

Measured with `cargo bench -p omera-scan --bench semantic_search` on
2026-12-14, Apple silicon, release profile.

The benchmark stores deterministic synthetic unit vectors at 768 dimensions
(the SigLIP 2 Base projection width) and times the exact cosine scan that
`Database::search_similar_files_in_scope` performs. It does not load an ONNX
model, so it measures the storage and ranking cost only.

| Indexed files | Unscoped top-50 p50 | Unscoped top-50 p95 | Empty-scope query p50 | Exact count |
|---:|---:|---:|---:|---:|
| 1,000 | 1.02 ms | 1.09 ms | 3.8 µs | 30 µs |
| 10,000 | 10.23 ms | 10.38 ms | 3.8 µs | 205 µs |
| 50,000 | 51.33 ms | 54.32 ms | 4.0 µs | 974 µs |

Embedding ingest throughput is roughly 4,500 vectors/s, which bounds a
re-index of a 50k library at about 11 s of database work before image decode
and inference are counted.

## What this means for the plan

- The scan is linear in the number of indexed files, as expected. At 50k a
  single unscoped query is ~51 ms of CPU while holding the database mutex; a
  scoped query that matches no rows is effectively free because SQLite filters
  before the distance loop.
- The 2,000-result offset cap in `search_by_text_prompt` is not the limiting
  cost at these sizes: the scan reads every in-scope embedding regardless of
  the limit, so the cap protects memory and pagination semantics rather than
  query time.
- A vector index is not yet justified by these numbers for libraries up to
  ~50k, but the query is on the UI thread's critical path at that size. If
  measured latency at the target library size exceeds ~50 ms p95 on the
  reference machine, the next step is a rebuildable index (see
  `docs/STORAGE_EVOLUTION.md`), not a larger cap.
- The database mutex is the real constraint at 50k: the scan blocks scans,
  thumbnail bookkeeping and curation writes for its duration. Moving the
  candidate read to a separate connection, or reading IDs first and scoring
  outside the lock, is cheaper than adding an index.

## Reproducing

```bash
cargo bench -p omera-scan --bench semantic_search
```

The benchmark is deterministic; the same machine should reproduce these
figures within a few percent.
