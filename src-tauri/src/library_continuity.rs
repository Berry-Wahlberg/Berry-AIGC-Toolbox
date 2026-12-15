//! IPC surface for the 1.0 library-continuity features: Eagle import, Inbox,
//! Smart Folders, and folder-level tags.
//!
//! Kept in its own module so `commands.rs` stays a list of thin adapters.

use std::collections::HashMap;

use omera_domain::{Folder, SmartFolder, Tag};
use omera_eagle::{
    preview_import, reset_import_markers, run_import, EagleImportOptions, EagleImportPreview,
    EagleImportReport,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::db;
use crate::AppState;

// --- Eagle import ----------------------------------------------------------

/// Preview an Eagle `.library` import without writing anything.
#[tauri::command]
pub fn eagle_import_preview(
    library_path: String,
    target_folder_id: i64,
    preview_limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<EagleImportPreview, String> {
    let db = db(&state)?;
    preview_import(
        &db,
        &EagleImportOptions {
            library_root: std::path::PathBuf::from(library_path),
            target_folder_id,
            target_album_id: None,
            preview_limit: preview_limit.unwrap_or(200).clamp(1, 5_000),
        },
    )
}

/// Run an Eagle `.library` import into a managed vault folder.
#[tauri::command]
pub async fn eagle_import_run(
    library_path: String,
    target_folder_id: i64,
    target_album_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<EagleImportReport, String> {
    let db_path = db(&state)?
        .path()
        .ok_or("Database has no path")?
        .to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        let db = omera_storage::Database::connect(&db_path).map_err(|e| e.to_string())?;
        run_import(
            &db,
            &EagleImportOptions {
                library_root: std::path::PathBuf::from(library_path),
                target_folder_id,
                target_album_id,
                preview_limit: 200,
            },
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Forget Eagle import markers so a later run re-imports from scratch.
#[tauri::command]
pub fn eagle_import_reset(state: State<'_, AppState>) -> Result<usize, String> {
    let db = db(&state)?;
    reset_import_markers(&db)
}

// --- Inbox ----------------------------------------------------------------

/// Counts backing the sidebar: unfiled Inbox items beside the per-folder ones.
#[derive(Debug, Clone, Serialize)]
pub struct SidebarCounts {
    /// Items with no folder: imports, captures and drops awaiting triage.
    pub inbox: i64,
    /// Per-folder counts.
    pub folders: HashMap<i64, i64>,
    /// Effective tag counts, including opt-in folder inheritance.
    pub tags: HashMap<i64, i64>,
}

/// Counts the sidebar renders, from one bounded aggregation each.
#[tauri::command]
pub fn get_sidebar_counts(state: State<'_, AppState>) -> Result<SidebarCounts, String> {
    let db = db(&state)?;
    Ok(SidebarCounts {
        inbox: db.count_unfiled().map_err(|e| e.to_string())?,
        folders: db.get_folder_file_counts().map_err(|e| e.to_string())?,
        tags: db.effective_tag_counts().map_err(|e| e.to_string())?,
    })
}

// --- Missing media album ---------------------------------------------------

/// The reserved system album that groups rows whose indexed path disappeared.
///
/// Its display name is localized by the UI; the stored name is a stable
/// placeholder so normal albums never collide with a user-chosen name.
#[tauri::command]
pub fn get_missing_album(state: State<'_, AppState>) -> Result<omera_domain::Album, String> {
    db(&state)?
        .ensure_system_album("missing")
        .map_err(|e| e.to_string())
}

/// Permanently remove missing rows from the library, with all their curation.
///
/// Present files are never removed: ids that are not marked missing are
/// ignored, and the returned count is how many missing rows were deleted.
#[tauri::command]
pub fn remove_missing_files(
    file_ids: Vec<i64>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    db(&state)?
        .remove_missing_files(&file_ids)
        .map_err(|e| e.to_string())
}

/// Re-point a missing row to a file the user chose on disk and restore it.
///
/// Keeps the row id, rating, tags, albums, stack membership and notes; only
/// the path and file facts change. Refuses when the row is not missing, the
/// chosen path does not exist, or another row already indexes that path.
#[tauri::command]
pub fn relink_missing_file(
    file_id: i64,
    new_path: String,
    state: State<'_, AppState>,
) -> Result<omera_domain::ImageFile, String> {
    let db = db(&state)?;
    let path = std::path::Path::new(&new_path);
    let meta = std::fs::metadata(path).map_err(|e| format!("Cannot read selected file: {e}"))?;
    if !meta.is_file() {
        return Err("Selected path is not a file".into());
    }
    let mut magic = [0u8; 16];
    let bytes_read = {
        use std::io::Read;
        let mut file =
            std::fs::File::open(path).map_err(|e| format!("Cannot read selected file: {e}"))?;
        file.read(&mut magic)
            .map_err(|e| format!("Cannot read selected file: {e}"))?
    };
    if omera_metadata::detect_container(&magic[..bytes_read]).is_none() {
        return Err("Selected file is not a supported media type".into());
    }
    let modified_at = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    db.relink_missing_file(file_id, &new_path, meta.len(), modified_at)
        .map_err(|e| e.to_string())?;
    db.get_file_by_id(file_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("no file with id {file_id}"))
}

// --- Smart Folders ---------------------------------------------------------

/// Create a persisted Smart Folder from a query string.
#[tauri::command]
pub fn create_smart_folder(
    name: String,
    query: String,
    sort_field: Option<String>,
    sort_direction: Option<String>,
    icon: Option<String>,
    state: State<'_, AppState>,
) -> Result<SmartFolder, String> {
    db(&state)?
        .create_smart_folder(
            &name,
            &query,
            sort_field.as_deref(),
            sort_direction.as_deref(),
            icon.as_deref(),
        )
        .map_err(|e| e.to_string())
}

/// All Smart Folders.
#[tauri::command]
pub fn list_smart_folders(state: State<'_, AppState>) -> Result<Vec<SmartFolder>, String> {
    db(&state)?.list_smart_folders().map_err(|e| e.to_string())
}

/// Edit a Smart Folder.
#[tauri::command]
pub fn update_smart_folder(
    id: i64,
    name: String,
    query: String,
    sort_field: Option<String>,
    sort_direction: Option<String>,
    icon: Option<String>,
    state: State<'_, AppState>,
) -> Result<SmartFolder, String> {
    db(&state)?
        .update_smart_folder(
            id,
            &name,
            &query,
            sort_field.as_deref(),
            sort_direction.as_deref(),
            icon.as_deref(),
        )
        .map_err(|e| e.to_string())
}

/// Duplicate a Smart Folder.
#[tauri::command]
pub fn duplicate_smart_folder(
    id: i64,
    new_name: String,
    state: State<'_, AppState>,
) -> Result<SmartFolder, String> {
    db(&state)?
        .duplicate_smart_folder(id, &new_name)
        .map_err(|e| e.to_string())
}

/// Delete a Smart Folder.
#[tauri::command]
pub fn delete_smart_folder(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    db(&state)?
        .delete_smart_folder(id)
        .map_err(|e| e.to_string())
}

/// Live counts for every Smart Folder, evaluated through the shared parser.
///
/// A rule whose query fails to parse is reported with `error` instead of
/// breaking the sidebar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartFolderCount {
    /// Smart Folder row id.
    pub id: i64,
    /// Number of rows the stored query returns.
    pub count: i64,
    /// Parse failure, when the stored query is invalid.
    pub error: Option<String>,
}

/// Counts for the Smart Folder section of the sidebar.
#[tauri::command]
pub fn smart_folder_counts(state: State<'_, AppState>) -> Result<Vec<SmartFolderCount>, String> {
    let db = db(&state)?;
    let folders = db.list_smart_folders().map_err(|e| e.to_string())?;
    let mut counts = Vec::with_capacity(folders.len());
    for folder in folders {
        match count_query(&db, &folder.query) {
            Ok(count) => counts.push(SmartFolderCount {
                id: folder.id,
                count,
                error: None,
            }),
            Err(error) => counts.push(SmartFolderCount {
                id: folder.id,
                count: 0,
                error: Some(error),
            }),
        }
    }
    Ok(counts)
}

fn count_query(db: &omera_storage::Database, query: &str) -> Result<i64, String> {
    let criteria = omera_domain::parse_query(query);
    let page = db
        .search_files_cursor_page(&omera_domain::SearchCriteria {
            limit: Some(1),
            ..criteria
        })
        .map_err(|e| e.to_string())?;
    Ok(page.total as i64)
}

/// File Inbox items into a folder without copying or moving the files.
///
/// Returns how many rows were filed. This is the Inbox batch action; the file
/// on disk is never touched, so it works for managed, linked and pipeline items
/// alike and never writes into a linked folder.
#[tauri::command]
pub fn file_inbox_items(
    file_ids: Vec<i64>,
    folder_id: i64,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let db = db(&state)?;
    if db
        .find_folder_by_id(folder_id)
        .map_err(|e| e.to_string())?
        .is_none()
    {
        return Err("folder not found".to_string());
    }
    let mut filed = 0;
    for file_id in file_ids {
        if db
            .file_into_folder(file_id, folder_id)
            .map_err(|e| e.to_string())?
        {
            filed += 1;
        }
    }
    Ok(filed)
}

// --- Folder tags -----------------------------------------------------------

/// Folder details the tag editor needs.
#[derive(Debug, Clone, Serialize)]
pub struct FolderTagView {
    /// The folder itself.
    pub folder: Folder,
    /// Tags attached to the folder.
    pub tags: Vec<Tag>,
}

/// Read a folder's own tags and its inheritance setting.
#[tauri::command]
pub fn get_folder_tags(
    folder_id: i64,
    state: State<'_, AppState>,
) -> Result<FolderTagView, String> {
    let db = db(&state)?;
    let folder = db
        .find_folder_by_id(folder_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "folder not found".to_string())?;
    let tags = db.list_folder_tags(folder_id).map_err(|e| e.to_string())?;
    Ok(FolderTagView { folder, tags })
}

/// Attach a tag to a folder.
#[tauri::command]
pub fn add_folder_tag(
    folder_id: i64,
    tag_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    db(&state)?
        .add_folder_tag(folder_id, tag_id)
        .map_err(|e| e.to_string())
}

/// Detach a tag from a folder.
#[tauri::command]
pub fn remove_folder_tag(
    folder_id: i64,
    tag_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    db(&state)?
        .remove_folder_tag(folder_id, tag_id)
        .map_err(|e| e.to_string())
}

/// Turn opt-in inheritance on or off for a folder.
#[tauri::command]
pub fn set_folder_inherit_tags(
    folder_id: i64,
    inherit: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    db(&state)?
        .set_folder_inherit_tags(folder_id, inherit)
        .map_err(|e| e.to_string())
}

/// A file's tags split by how they apply.
#[derive(Debug, Clone, Serialize)]
pub struct FileTagBreakdown {
    /// Tags applied to the file itself or to its own folder.
    pub direct: Vec<Tag>,
    /// Tags reaching the file through an ancestor folder's inheritance.
    pub inherited: Vec<Tag>,
}

/// Direct and inherited tags for one file, for the Inspector.
#[tauri::command]
pub fn get_file_tag_breakdown(
    file_id: i64,
    state: State<'_, AppState>,
) -> Result<FileTagBreakdown, String> {
    let (direct, inherited) = db(&state)?
        .file_tag_breakdown(file_id)
        .map_err(|e| e.to_string())?;
    Ok(FileTagBreakdown { direct, inherited })
}
