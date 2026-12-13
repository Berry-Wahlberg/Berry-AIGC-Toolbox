//! Read-only importer for an Eagle 4 `.library` folder.
//!
//! The reader is deliberately separate from the `berry.db` migration: Eagle's
//! on-disk format is its own private schema, not a SQLite database. Nothing here
//! writes to the source; the only writes Omera performs are copies into a
//! managed vault.
//!
//! Layout (verified against real 4.0.0 libraries):
//!
//! ```text
//! MyLibrary.library/
//! ├── metadata.json          # folder tree, smartFolders, tagsGroups
//! ├── tags.json              # { historyTags, starredTags }
//! └── images/
//!     └── <ITEMID>.info/
//!         ├── metadata.json  # per-item metadata
//!         └── <original>.<ext>
//! ```

mod importer;
mod model;
mod reader;

pub use importer::{
    container_for, preview_import, reset_import_markers, run_import, EagleImportOptions,
    EagleImportPreview, EagleImportReport, EagleImportStatus, ItemOutcome,
};
pub use model::{EagleFolder, EagleItem};
pub use reader::{read_library, EagleLibrary, EagleReadError};

/// Test-only access to the source fingerprint used by import runs.
#[doc(hidden)]
pub fn importer_digest_for_test(root: &std::path::Path) -> String {
    importer::directory_fingerprint(root).unwrap_or_default()
}
