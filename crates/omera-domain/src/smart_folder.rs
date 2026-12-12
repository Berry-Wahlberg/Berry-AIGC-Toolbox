//! Smart Folders: persisted rule-based collections over the existing query grammar.

use serde::{Deserialize, Serialize};

/// A saved search that behaves like a sidebar folder.
///
/// The stored `query` string is the source of truth, not a normalized AST, so
/// a Smart Folder keeps working as the grammar grows. `grammar_version` records
/// the parser that wrote it so a rule created before a breaking change can be
/// flagged instead of silently reinterpreted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartFolder {
    /// Database row ID.
    pub id: i64,
    /// Display name, unique among Smart Folders.
    pub name: String,
    /// Query string evaluated by the shared search parser.
    pub query: String,
    /// Grammar revision that wrote `query`.
    pub grammar_version: i64,
    /// Optional sort field applied when the folder is opened.
    #[serde(default)]
    pub sort_field: Option<String>,
    /// Optional sort direction applied when the folder is opened.
    #[serde(default)]
    pub sort_direction: Option<String>,
    /// Optional icon identifier for the sidebar row.
    #[serde(default)]
    pub icon: Option<String>,
    /// Creation timestamp (ISO-8601 string).
    pub created_at: String,
    /// Last edit timestamp (ISO-8601 string).
    pub updated_at: String,
}

/// Current grammar revision stored with new Smart Folders.
pub const SMART_FOLDER_GRAMMAR_VERSION: i64 = 1;
