//! A capture pairing row.
//!
//! The token itself is never stored here: `token_ref` points at the OS
//! credential store, so a copied database cannot leak a pairing token.

use serde::{Deserialize, Serialize};

/// One row of `capture_pairings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturePairing {
    /// Database row id.
    pub id: i64,
    /// `keyring:<uuid>` reference to the secret in the OS credential store.
    pub token_ref: String,
    /// When the pairing was created, as an ISO-8601 UTC string.
    pub created_at: String,
    /// When it was revoked, if it has been.
    #[serde(default)]
    pub revoked_at: Option<String>,
    /// Last successful use, for the Settings "last used" line.
    #[serde(default)]
    pub last_used_at: Option<String>,
}
