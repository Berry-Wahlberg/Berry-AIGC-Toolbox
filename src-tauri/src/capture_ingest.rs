//! Clipboard, drag-and-drop and capture IPC for issue #461.
//!
//! The shell stays thin: it validates the destination, hands the bytes or the
//! dropped paths to `omera_scan::ingest`, and publishes the same
//! `library-files-changed` event a scan does so the gallery refreshes without
//! a restart.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use omera_scan::ingest::{
    find_duplicate_for_path, hash_file, ingest_bytes, ingest_path, resolve_destination,
    DuplicateMatch, DuplicatePolicy, IngestBytes, IngestChannel, IngestOutcome, IngestRequest,
    IngestStatus,
};
use omera_scan::ScanStats;
use omera_storage::Database;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::commands::db;
use crate::watcher::LibraryFilesChanged;
use crate::AppState;

/// What the UI sends when it has image bytes in hand.
#[derive(Debug, Clone, Deserialize)]
pub struct ClipboardPayload {
    /// Suggested file name; the extension is corrected from the magic bytes.
    pub name: String,
    /// The bytes, base64 encoded (the Tauri IPC bridge has no binary channel).
    pub bytes_base64: String,
    /// Chosen destination folder id, or `null` for the Inbox.
    pub folder_id: Option<i64>,
    /// Reuse an existing identical item instead of storing a second copy.
    #[serde(default)]
    pub reuse_existing: bool,
}

/// Result of one capture request.
#[derive(Debug, Clone, Serialize)]
pub struct CaptureReport {
    /// One entry per input file.
    pub items: Vec<IngestOutcome>,
    /// Number of items stored or already present.
    pub imported: usize,
    /// Ids that should be selected after the refresh.
    pub file_ids: Vec<i64>,
    /// Destination folder id, or `null` when the items went to the Inbox.
    pub folder_id: Option<i64>,
}

impl CaptureReport {
    fn new(items: Vec<IngestOutcome>, folder_id: Option<i64>) -> Self {
        let imported = items
            .iter()
            .filter(|item| matches!(item.status, IngestStatus::Stored | IngestStatus::Duplicate))
            .count();
        let file_ids = items.iter().filter_map(|item| item.file_id).collect();
        Self {
            items,
            imported,
            file_ids,
            folder_id,
        }
    }
}

/// A duplicate found before anything is copied.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicatePrompt {
    /// Index of the input that matched.
    pub index: usize,
    /// Display name of the input.
    pub name: String,
    /// The existing library item.
    #[serde(flatten)]
    pub existing: DuplicateMatch,
}

/// Path of the SQLite file the capture worker opens for itself.
///
/// Captures run off the UI thread and can take seconds for a 50-file drop, so
/// the shared `Mutex<Database>` is never held across one. Each worker opens its
/// own connection to the same database file instead, matching the Eagle import.
fn database_path(state: &State<'_, AppState>) -> Result<PathBuf, String> {
    db(state)?
        .path()
        .ok_or_else(|| "Database has no path".to_string())
        .map(Path::to_path_buf)
}

fn emit_refresh(app: &AppHandle, folder_id: Option<i64>) {
    // An Inbox capture belongs to no folder, but the gallery still has to learn
    // that the library changed, so the event carries folder id 0 — the same
    // "anything" signal the watcher sends for cross-folder changes.
    let folder_id = folder_id.unwrap_or(0);
    let _ = app.emit(
        "library-files-changed",
        LibraryFilesChanged {
            folder_id,
            stats: empty_stats(folder_id),
        },
    );
}

fn empty_stats(folder_id: i64) -> ScanStats {
    ScanStats {
        folder_id,
        found: 0,
        added: 0,
        updated: 0,
        unchanged: 0,
        removed: 0,
        failed: 0,
        duration_ms: 0,
        walk_errors: 0,
    }
}

fn decode_base64(value: &str) -> Result<Vec<u8>, String> {
    base64::Engine::decode(&base64::engine::general_purpose::STANDARD, value.as_bytes())
        .map_err(|_| "The captured image could not be decoded".to_string())
}

/// Progress payload for a drop in flight.
#[derive(Debug, Clone, Serialize)]
pub struct CaptureProgress {
    /// Destination folder id, or `null` for the Inbox.
    pub folder_id: Option<i64>,
    /// Files finished so far.
    pub completed: usize,
    /// Files in the batch.
    pub total: usize,
    /// Name of the file just finished.
    pub name: String,
    /// How many items were stored so far.
    pub stored: usize,
    /// How many matched an existing item.
    pub duplicates: usize,
    /// How many failed so far.
    pub failed: usize,
}

/// Emits `omera://capture-progress` after each file so a large drop shows
/// progress instead of a frozen dialog.
struct CaptureProgressEmitter {
    app: AppHandle,
    folder_id: Option<i64>,
    total: usize,
}

impl CaptureProgressEmitter {
    fn report(&self, completed: usize, outcomes: &[IngestOutcome]) {
        let count =
            |status: IngestStatus| outcomes.iter().filter(|item| item.status == status).count();
        let progress = CaptureProgress {
            folder_id: self.folder_id,
            completed,
            total: self.total,
            name: outcomes
                .last()
                .map(|item| item.name.clone())
                .unwrap_or_default(),
            stored: count(IngestStatus::Stored),
            duplicates: count(IngestStatus::Duplicate),
            failed: count(IngestStatus::Failed),
        };
        let _ = self.app.emit("omera://capture-progress", &progress);
        let _ = self.app.emit("berry://capture-progress", &progress);
    }
}

/// Publish image bytes captured from the clipboard into the vault.
///
/// The destination defaults to the Inbox; a linked folder is refused before
/// anything is written.
#[tauri::command]
pub async fn capture_clipboard_image(
    payload: ClipboardPayload,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CaptureReport, String> {
    let db_path = database_path(&state)?;
    {
        // Validate the destination on the caller's thread so a linked folder is
        // refused before any work is queued.
        let database = db(&state)?;
        resolve_destination(&database, payload.folder_id)?;
    }
    let bytes = decode_base64(&payload.bytes_base64)?;
    let folder_id = payload.folder_id;
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let database = Database::connect(&db_path).map_err(|error| error.to_string())?;
        let (destination, vault) = resolve_destination(&database, folder_id)?;
        let item = IngestBytes {
            name: &payload.name,
            bytes: &bytes,
            source_url: None,
            source_title: None,
        };
        let request = IngestRequest {
            destination_dir: destination.as_deref(),
            vault: &vault,
            folder_id,
            channel: IngestChannel::Paste,
            duplicate_policy: if payload.reuse_existing {
                DuplicatePolicy::ReuseExisting
            } else {
                DuplicatePolicy::KeepCopy
            },
            canceled: &|| false,
        };
        ingest_bytes(&database, &request, &item)
    })
    .await
    .map_err(|error| error.to_string())??;
    emit_refresh(&app, folder_id);
    Ok(CaptureReport::new(vec![outcome], folder_id))
}

/// Import files dropped from the operating system, one outcome per file.
///
/// A drop can mix items with and without a stored hash; duplicates are found by
/// hashing each source while it is copied, and reused when `reuse_existing` is
/// set. Nothing is written into a linked folder.
///
/// Cancellation is cooperative: `cancel_capture_ingest` flips the shared flag,
/// the current item finishes its atomic publication, and the rest are reported
/// as canceled with no record and no file.
#[tauri::command]
pub async fn capture_drop_files(
    paths: Vec<String>,
    folder_id: Option<i64>,
    reuse_existing: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CaptureReport, String> {
    if paths.is_empty() {
        return Ok(CaptureReport::new(Vec::new(), folder_id));
    }
    let db_path = database_path(&state)?;
    {
        let database = db(&state)?;
        resolve_destination(&database, folder_id)?;
    }

    state.capture_cancel.store(false, Ordering::SeqCst);
    let cancel_flag: Arc<AtomicBool> = state.capture_cancel.clone();
    let progress = CaptureProgressEmitter {
        app: app.clone(),
        folder_id,
        total: paths.len(),
    };
    let dropped: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let items = tauri::async_runtime::spawn_blocking(move || {
        let database = Database::connect(&db_path).map_err(|error| error.to_string())?;
        let (destination, vault) = resolve_destination(&database, folder_id)?;
        let canceled = || cancel_flag.load(Ordering::SeqCst);
        let request = IngestRequest {
            destination_dir: destination.as_deref(),
            vault: &vault,
            folder_id,
            channel: IngestChannel::Drop,
            duplicate_policy: if reuse_existing {
                DuplicatePolicy::ReuseExisting
            } else {
                DuplicatePolicy::KeepCopy
            },
            canceled: &canceled,
        };
        let mut outcomes = Vec::with_capacity(dropped.len());
        for (index, path) in dropped.iter().enumerate() {
            outcomes.push(ingest_path(&database, &request, path));
            progress.report(index + 1, &outcomes);
        }
        Ok::<_, String>(outcomes)
    })
    .await
    .map_err(|error| error.to_string())??;

    if items.iter().any(|item| item.status == IngestStatus::Stored) {
        emit_refresh(&app, folder_id);
    }
    Ok(CaptureReport::new(items, folder_id))
}

/// Stop an in-flight drop, paste or capture as soon as the current file ends.
#[tauri::command]
pub fn cancel_capture_ingest(state: State<'_, AppState>) -> bool {
    state.capture_cancel.store(true, Ordering::SeqCst);
    true
}

/// Duplicates among dropped paths, checked before the UI asks what to do.
///
/// Only paths that already have a stored hash can match; items imported before
/// the hash column existed are covered by the lazy backfill, not by this call.
#[tauri::command]
pub async fn find_dropped_duplicates(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<DuplicatePrompt>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let db_path = database_path(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let database = Database::connect(&db_path).map_err(|error| error.to_string())?;
        Ok::<_, String>(
            paths
                .into_iter()
                .enumerate()
                .filter_map(|(index, path)| {
                    let path = PathBuf::from(path);
                    prompt_for(&database, index, &path)
                })
                .collect(),
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

fn prompt_for(database: &Database, index: usize, path: &Path) -> Option<DuplicatePrompt> {
    find_duplicate_for_path(database, path)
        .ok()
        .flatten()
        .map(|existing| DuplicatePrompt {
            index,
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default(),
            existing,
        })
}

/// Resume point for the lazy content-hash backfill.
const BACKFILL_CURSOR_KEY: &str = "capture_backfill:cursor";

/// Rows hashed per backfill call.
///
/// Bounded on purpose: the caller decides how often to ask, so hashing a large
/// pre-1.0 library never becomes a startup scan that blocks the gallery.
const BACKFILL_PAGE: usize = 200;

/// Outcome of one bounded backfill step.
#[derive(Debug, Clone, Serialize)]
pub struct BackfillOutcome {
    /// Rows that received a hash.
    pub hashed: usize,
    /// Rows whose file was missing or unreadable this pass.
    pub unreadable: usize,
    /// Whether another call would find more work.
    pub more: bool,
}

/// Hash a bounded slice of items that predate `files.content_hash`.
///
/// Existing rows were scanned before the column existed, so duplicates among
/// them cannot be detected until they are hashed once. This walks one page at a
/// time and remembers its cursor, so repeated idle calls finish the job without
/// touching the same rows twice in a row.
#[tauri::command]
pub async fn backfill_content_hashes(
    state: State<'_, AppState>,
) -> Result<BackfillOutcome, String> {
    let db_path = database_path(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let database = Database::connect(&db_path).map_err(|error| error.to_string())?;
        let cursor = database
            .meta_get(BACKFILL_CURSOR_KEY)
            .map_err(|error| error.to_string())?
            .and_then(|value| value.parse::<i64>().ok());
        let rows = database
            .list_files_without_content_hash(cursor, BACKFILL_PAGE)
            .map_err(|error| error.to_string())?;
        let mut hashed = 0usize;
        let mut unreadable = 0usize;
        let mut last_id = cursor;
        for (file_id, path) in &rows {
            last_id = Some(*file_id);
            match hash_file(Path::new(path)) {
                Ok(hash) => {
                    database
                        .set_file_content_hash(*file_id, Some(&hash))
                        .map_err(|error| error.to_string())?;
                    hashed += 1;
                }
                Err(_) => unreadable += 1,
            }
        }
        let more = rows.len() == BACKFILL_PAGE;
        let next_cursor = if more {
            last_id
        } else {
            // A full pass is complete; start over so rows added later (or
            // files that were temporarily missing) are picked up next time.
            None
        };
        match next_cursor {
            Some(value) => database
                .meta_set(BACKFILL_CURSOR_KEY, &value.to_string())
                .map_err(|error| error.to_string())?,
            None => database
                .meta_delete(BACKFILL_CURSOR_KEY)
                .map_err(|error| error.to_string())?,
        }
        Ok(BackfillOutcome {
            hashed,
            unreadable,
            more,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}
