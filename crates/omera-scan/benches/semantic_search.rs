//! Semantic search baseline: exact cosine scan over stored embeddings.
//!
//! Measures what `docs/NL_SEARCH_PLAN.md` P3 needs before a vector index is
//! considered: query latency and candidate-count cost for unscoped and scoped
//! semantic ranking at 1k, 10k and 50k indexed files.
//!
//! The embeddings are synthetic (deterministic pseudo-random unit vectors at
//! the SigLIP 2 Base width) so the run is reproducible and does not need a
//! model or media. It measures the SQLite read + distance loop, which is the
//! part a vector index would replace.

use omera_domain::{Container, ImageFile, SearchCriteria};
use omera_storage::Database;
use std::time::Instant;

const DIM: usize = 768;

/// Deterministic unit vector, so every run scores the same data.
fn synthetic_embedding(seed: u64) -> Vec<f32> {
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let mut vector = Vec::with_capacity(DIM);
    let mut sum_sq = 0.0f64;
    for _ in 0..DIM {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let value = ((state >> 33) as f64 / (1u64 << 31) as f64) - 1.0;
        sum_sq += value * value;
        vector.push(value as f32);
    }
    let norm = sum_sq.sqrt() as f32;
    for value in &mut vector {
        *value /= norm;
    }
    vector
}

fn image(folder_id: i64, index: usize) -> ImageFile {
    ImageFile {
        id: None,
        folder_id: Some(folder_id),
        path: format!("/benchmark_media/semantic_{index:06}.png"),
        size_bytes: 1_000_000 + index as u64,
        modified_at: 1_700_000_000 + index as i64,
        container: Container::Png,
        metadata: None,
        rating: None,
        aesthetic_score: None,
        motion_score: None,
        is_favorite: false,
        is_nsfw: false,
        stack_id: None,
        stack_order: 0,
        notes: None,
        source_url: None,
        content_hash: None,
        source_title: None,
        captured_at: None,
        capture_channel: None,
        missing_at: None,
    }
}

fn percentile(sorted: &[std::time::Duration], fraction: f64) -> std::time::Duration {
    if sorted.is_empty() {
        return std::time::Duration::ZERO;
    }
    let index = ((sorted.len() as f64 - 1.0) * fraction).round() as usize;
    sorted[index]
}

fn benchmark(size: usize) {
    let temp_dir = tempfile::tempdir().expect("tempdir");
    let db = Database::connect(&temp_dir.path().join("omera.db")).expect("open db");
    let folder = db
        .add_folder(temp_dir.path().to_string_lossy().as_ref())
        .expect("folder");
    let other = db
        .add_folder("/benchmark_media/other")
        .expect("second folder");

    println!("\n=== Semantic search baseline: {size} indexed files ===");

    let ingest_start = Instant::now();
    for index in 0..size {
        let file = image(folder.id, index);
        let id = db.upsert_file(&file).expect("upsert");
        db.upsert_file_embedding(id, "siglip2-base", &synthetic_embedding(index as u64))
            .expect("embedding");
    }
    println!(
        "Indexed {size} embeddings in {:.2?} ({:.0}/s)",
        ingest_start.elapsed(),
        size as f64 / ingest_start.elapsed().as_secs_f64()
    );

    let query = synthetic_embedding(u64::MAX / 2);
    let limit = 50;
    let iterations = 20;

    let mut latencies = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        let matches = db
            .search_similar_files("siglip2-base", &query, limit)
            .expect("search");
        latencies.push(start.elapsed());
        assert_eq!(matches.len(), limit);
    }
    latencies.sort();
    println!(
        "Unscoped top-{limit}: p50 = {:.2?}, p95 = {:.2?}",
        percentile(&latencies, 0.5),
        percentile(&latencies, 0.95)
    );

    let mut latencies = Vec::with_capacity(iterations);
    let scope = SearchCriteria {
        folder_id: Some(other.id),
        ..Default::default()
    };
    for _ in 0..iterations {
        let start = Instant::now();
        let matches = db
            .search_similar_files_in_scope("siglip2-base", &query, Some(&scope), limit)
            .expect("scoped search");
        latencies.push(start.elapsed());
        assert!(matches.is_empty(), "the scope holds no embeddings");
    }
    latencies.sort();
    println!(
        "Scoped to an empty folder: p50 = {:.2?}, p95 = {:.2?}",
        percentile(&latencies, 0.5),
        percentile(&latencies, 0.95)
    );

    let count_start = Instant::now();
    let total = db
        .count_similar_candidates_in_scope("siglip2-base", None)
        .expect("count");
    println!(
        "Exact in-scope candidate count: {total} in {:.2?}",
        count_start.elapsed()
    );
}

fn main() {
    println!("Semantic search baseline (exact scan, {DIM}-dim, int8-size model shape)");
    for size in [1_000usize, 10_000, 50_000] {
        benchmark(size);
    }
}
