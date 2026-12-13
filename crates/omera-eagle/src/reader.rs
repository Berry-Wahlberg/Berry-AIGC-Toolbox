//! Read-only parsing of an Eagle `.library` directory.
//!
//! The reader never opens a file for writing and never follows an item's media
//! path outside the `.info` directory that declares it.

use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::model::{EagleFolder, EagleItem, RawFolder, RawItem, RawLibraryMetadata, RawTags};

/// A fully read Eagle library: folders, items and unsupported-record notes.
#[derive(Debug, Clone, Default)]
pub struct EagleLibrary {
    /// Library root (the `.library` directory).
    pub root: PathBuf,
    /// The folder tree, flattened with parents resolved.
    pub folders: Vec<EagleFolder>,
    /// Every item discovered, including trashed and unsupported ones.
    pub items: Vec<EagleItem>,
    /// Count of `<id>.info` directories that held no media file.
    pub empty_items: usize,
    /// Folders Eagle marks as encrypted, reported as unsupported.
    pub password_protected_folders: usize,
    /// Tag names declared in `tags.json`, for reporting.
    pub declared_tags: Vec<String>,
}

/// Failures that make a library unreadable as a whole.
#[derive(Debug, Error)]
pub enum EagleReadError {
    /// The path is not an Eagle library directory.
    #[error("not an Eagle library: {0}")]
    NotALibrary(PathBuf),
    /// `metadata.json` is missing or unreadable.
    #[error("cannot read {path}: {source}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// `metadata.json` is present but not valid JSON in the expected shape.
    #[error("invalid Eagle metadata at {path}: {source}")]
    Malformed {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

impl EagleLibrary {
    /// Look up a parsed folder by its Eagle id.
    pub fn folder(&self, id: &str) -> Option<&EagleFolder> {
        self.folders.iter().find(|folder| folder.id == id)
    }
}

/// Read an Eagle `.library` directory into memory.
///
/// A missing or malformed `metadata.json` is fatal: without the folder tree the
/// import cannot place items. A malformed per-item `metadata.json` is not:
/// the item is still imported with its file facts, which is what a user with a
/// single damaged record expects.
pub fn read_library(root: &Path) -> Result<EagleLibrary, EagleReadError> {
    if !root.is_dir() {
        return Err(EagleReadError::NotALibrary(root.to_path_buf()));
    }
    let metadata_path = root.join("metadata.json");
    if !metadata_path.is_file() {
        return Err(EagleReadError::NotALibrary(root.to_path_buf()));
    }

    let metadata_text =
        std::fs::read_to_string(&metadata_path).map_err(|source| EagleReadError::Metadata {
            path: metadata_path.clone(),
            source,
        })?;
    let raw_metadata: RawLibraryMetadata =
        serde_json::from_str(&metadata_text).map_err(|source| EagleReadError::Malformed {
            path: metadata_path.clone(),
            source,
        })?;

    let mut folders = Vec::new();
    let mut password_protected_folders = 0;
    for folder in &raw_metadata.folders {
        flatten_folder(folder, None, &mut folders, &mut password_protected_folders);
    }

    // `tags.json` is optional and only informs reporting; a missing file must
    // not fail an import.
    let declared_tags = read_library_tags(root)
        .map(|tags| tags.tokens())
        .unwrap_or_default();

    let images_dir = root.join("images");
    let mut items = Vec::new();
    let mut empty_items = 0;
    if images_dir.is_dir() {
        let entries =
            std::fs::read_dir(&images_dir).map_err(|source| EagleReadError::Metadata {
                path: images_dir.clone(),
                source,
            })?;
        let mut info_dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_dir()
                    && path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("info"))
            })
            .collect();
        // Stable order keeps previews and follow-up runs deterministic.
        info_dirs.sort();

        for info_dir in info_dirs {
            match read_item(&info_dir) {
                Some(item) => items.push(item),
                None => empty_items += 1,
            }
        }
    }

    Ok(EagleLibrary {
        root: root.to_path_buf(),
        folders,
        items,
        empty_items,
        password_protected_folders,
        declared_tags,
    })
}

fn read_library_tags(root: &Path) -> Option<RawTags> {
    let text = std::fs::read_to_string(root.join("tags.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn flatten_folder(
    folder: &RawFolder,
    parent_id: Option<&str>,
    out: &mut Vec<EagleFolder>,
    password_protected: &mut usize,
) {
    if folder.id.trim().is_empty() {
        return;
    }
    let encrypted = folder.password.as_deref().is_some_and(|p| !p.is_empty())
        || folder.password_tips.is_some()
        || folder.password_tips_alias.is_some();
    if encrypted {
        *password_protected += 1;
    }
    out.push(EagleFolder {
        id: folder.id.clone(),
        name: folder.name.clone(),
        parent_id: parent_id.map(str::to_string),
        password_protected: encrypted,
        tags: crate::model::json_string_list(&folder.tags),
    });
    for child in &folder.children {
        flatten_folder(child, Some(&folder.id), out, password_protected);
    }
}

fn read_item(info_dir: &Path) -> Option<EagleItem> {
    let metadata_path = info_dir.join("metadata.json");
    // An info directory without a media file still has to be reported (it may
    // hold only Eagle's thumbnail, which is never the source). Point its media
    // at a name that cannot exist so the plan classifies it as broken instead
    // of silently dropping it.
    let media_path =
        find_media_file(info_dir).unwrap_or_else(|| info_dir.join("__missing_media__"));

    let raw_item = std::fs::read_to_string(&metadata_path)
        .ok()
        .and_then(|text| serde_json::from_str::<RawItem>(&text).ok())
        .unwrap_or_else(|| RawItem {
            // No readable metadata: derive what the directory itself proves.
            id: info_dir
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default()
                .to_string(),
            name: media_path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default()
                .to_string(),
            ext: media_path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        });

    Some(raw_item.into_item(media_path, metadata_path))
}

/// Find the original media file inside an `<id>.info` directory.
///
/// Eagle also writes `<name>_thumbnail.png`; that is not the item's source and
/// is never imported. A directory holding only thumbnails has no media.
fn find_media_file(info_dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(info_dir).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let lower = name.to_ascii_lowercase();
            !lower.ends_with("_thumbnail.png")
                && lower != "metadata.json"
                && !lower.ends_with(".json")
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}
