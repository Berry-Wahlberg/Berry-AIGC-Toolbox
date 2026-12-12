//! Parsed shapes of Eagle's JSON files.
//!
//! Every field is optional or defaulted: the format is Eagle's private schema
//! and differs between libraries, so a missing field must degrade, not panic.

use std::path::PathBuf;

use serde::Deserialize;

/// One item (an image or video) in an Eagle library.
#[derive(Debug, Clone, Default)]
pub struct EagleItem {
    /// Eagle's stable item id; the import idempotency key.
    pub id: String,
    /// Display name as Eagle shows it.
    pub name: String,
    /// Lowercase extension without the dot.
    pub ext: String,
    /// Declared size in bytes; the on-disk file is authoritative.
    pub size: u64,
    /// Folder ids this item belongs to. May be empty (unfiled) or hold several.
    pub folders: Vec<String>,
    /// Tag names, or raw tokens when a library stores ids instead of names.
    pub tags: Vec<String>,
    /// Source page for web-sourced items.
    pub url: Option<String>,
    /// Free-form annotation; becomes `files.notes`.
    pub annotation: Option<String>,
    /// Eagle's 0–5 star rating.
    pub star: Option<u8>,
    /// Whether the item sits in Eagle's trash.
    pub is_deleted: bool,
    /// Raw `palettes` array, kept verbatim in metadata for a later color index.
    pub palettes: Vec<String>,
    /// The item's media file inside `<id>.info/`.
    pub media_path: PathBuf,
    /// The sidecar metadata file inside `<id>.info/`.
    pub metadata_path: PathBuf,
}

/// One node of Eagle's folder tree.
#[derive(Debug, Clone, Default)]
pub struct EagleFolder {
    /// Eagle's folder id.
    pub id: String,
    /// Folder name as shown in the sidebar.
    pub name: String,
    /// Parent id; `None` for a top-level folder.
    pub parent_id: Option<String>,
    /// Whether Eagle marks this folder as encrypted.
    pub password_protected: bool,
    /// Tags Eagle itself attaches to the folder.
    pub tags: Vec<String>,
}

impl EagleFolder {
    /// The sanitized relative path of this folder below the library root.
    ///
    /// Each segment is stripped of path separators and Windows-reserved
    /// characters so a hostile `metadata.json` cannot escape the vault.
    pub fn safe_segment(&self) -> String {
        let cleaned: String = self
            .name
            .chars()
            .map(|ch| match ch {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
                other => other,
            })
            .collect();
        let trimmed = cleaned.trim().trim_matches('.').trim();
        if trimmed.is_empty() {
            format!("Folder {}", self.id)
        } else {
            trimmed.to_string()
        }
    }
}

// --- Raw JSON shapes -------------------------------------------------------

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawLibraryMetadata {
    #[serde(default)]
    pub folders: Vec<RawFolder>,
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawFolder {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub children: Vec<RawFolder>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub password_tips: Option<String>,
    #[serde(default, alias = "passwordTips")]
    pub password_tips_alias: Option<String>,
    #[serde(default)]
    pub tags: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawTags {
    #[serde(default, rename = "historyTags")]
    pub history_tags: Vec<serde_json::Value>,
    #[serde(default, rename = "starredTags")]
    pub starred_tags: Vec<serde_json::Value>,
}

impl RawTags {
    /// Tag tokens from both arrays, de-duplicated in declaration order.
    pub(crate) fn tokens(&self) -> Vec<String> {
        let mut out = json_string_list(&self.history_tags);
        for token in json_string_list(&self.starred_tags) {
            if !out.contains(&token) {
                out.push(token);
            }
        }
        out
    }
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub ext: String,
    #[serde(default)]
    pub size: serde_json::Value,
    #[serde(default)]
    pub folders: Vec<serde_json::Value>,
    #[serde(default)]
    pub tags: Vec<serde_json::Value>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub annotation: Option<String>,
    #[serde(default)]
    pub star: serde_json::Value,
    #[serde(default, rename = "isDeleted")]
    pub is_deleted: bool,
    #[serde(default)]
    pub palettes: Vec<serde_json::Value>,
}

impl RawItem {
    pub(crate) fn into_item(self, media_path: PathBuf, metadata_path: PathBuf) -> EagleItem {
        EagleItem {
            id: self.id,
            name: self.name,
            ext: self.ext.trim_start_matches('.').to_lowercase(),
            size: json_u64(&self.size),
            folders: json_string_list(&self.folders),
            tags: json_string_list(&self.tags),
            url: self.url.filter(|u| !u.trim().is_empty()),
            annotation: self.annotation.filter(|a| !a.trim().is_empty()),
            star: json_star(&self.star),
            is_deleted: self.is_deleted,
            palettes: json_string_list(&self.palettes),
            media_path,
            metadata_path,
        }
    }
}

/// Coerce a JSON number-or-string into a `u64`; unknown shapes become zero.
pub(crate) fn json_u64(value: &serde_json::Value) -> u64 {
    match value {
        serde_json::Value::Number(number) => number.as_u64().unwrap_or(0),
        serde_json::Value::String(text) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// Eagle stores ids, names and objects interchangeably in several arrays.
///
/// Strings are taken verbatim; an object's `name` is used when present (tag
/// groups and some folder references are objects); numbers are stringified so
/// a numeric id survives as its token.
pub(crate) fn json_string_list(values: &[serde_json::Value]) -> Vec<String> {
    let mut out = Vec::new();
    for value in values {
        let token = match value {
            serde_json::Value::String(text) => text.trim().to_string(),
            serde_json::Value::Number(number) => number.to_string(),
            serde_json::Value::Object(object) => object
                .get("name")
                .or_else(|| object.get("id"))
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .trim()
                .to_string(),
            _ => String::new(),
        };
        if !token.is_empty() && !out.contains(&token) {
            out.push(token);
        }
    }
    out
}

fn json_star(value: &serde_json::Value) -> Option<u8> {
    let raw = match value {
        serde_json::Value::Number(number) => number.as_f64()?,
        serde_json::Value::String(text) => text.trim().parse().ok()?,
        _ => return None,
    };
    if !raw.is_finite() {
        return None;
    }
    Some(raw.clamp(0.0, 5.0).round() as u8)
}
