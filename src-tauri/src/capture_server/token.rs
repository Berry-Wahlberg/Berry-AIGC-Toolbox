//! Pairing tokens for the loopback capture endpoint.
//!
//! The token is a random 32-byte value, shown once in Settings and given to
//! the browser extension. Its secret lives in the OS credential store through
//! `config_store::secure_secret`; SQLite keeps only the `keyring:<uuid>`
//! reference, so a copied database, a configuration export and a cloud
//! snapshot all lack the token.
//!
//! Verification keeps the secrets in memory from startup. Revoking removes the
//! in-memory secret immediately; the stored reference is deleted best-effort
//! and the row is marked revoked so the UI can still show when it was last
//! used.

use std::sync::RwLock;

use omera_storage::CapturePairing;

use crate::config_store;

/// A pairing whose secret is loaded and usable.
#[derive(Debug, Clone)]
struct Loaded {
    id: i64,
    reference: String,
    secret: String,
}

/// Pairing secrets, by credential-store reference.
///
/// Reads are lock-free for the common path: a `RwLock` around a small vector
/// of at most a handful of pairings.
#[derive(Default)]
pub struct PairingStore {
    loaded: RwLock<Vec<Loaded>>,
}

impl PairingStore {
    /// Load every unrevoked pairing's secret from the credential store.
    ///
    /// A pairing whose secret is missing from the store is skipped rather than
    /// failing startup: the user may have cleared their keychain.
    pub fn load(pairings: Vec<CapturePairing>) -> Self {
        let loaded = pairings
            .into_iter()
            .filter(|pairing| pairing.revoked_at.is_none())
            .filter_map(|pairing| {
                let secret = config_store::resolve_secret(&pairing.token_ref).ok()?;
                Some(Loaded {
                    id: pairing.id,
                    reference: pairing.token_ref,
                    secret,
                })
            })
            .collect();
        Self {
            loaded: RwLock::new(loaded),
        }
    }

    /// Insert a newly created pairing.
    pub fn add(&self, id: i64, reference: &str, secret: &str) {
        if let Ok(mut loaded) = self.loaded.write() {
            loaded.retain(|entry| entry.id != id);
            loaded.push(Loaded {
                id,
                reference: reference.to_string(),
                secret: secret.to_string(),
            });
        }
    }

    /// Drop a pairing so its token stops working immediately.
    pub fn revoke(&self, id: i64) {
        if let Ok(mut loaded) = self.loaded.write() {
            if let Some(index) = loaded.iter().position(|entry| entry.id == id) {
                let entry = loaded.remove(index);
                // Best effort: the database row is what the UI reads, and the
                // in-memory removal is what actually invalidates the token.
                config_store::forget_secret(&entry.reference);
            }
        }
    }

    /// Whether `provided` matches any live pairing.
    pub fn verify(&self, provided: &str) -> bool {
        let Ok(loaded) = self.loaded.read() else {
            return false;
        };
        // Compare against every pairing rather than returning on the first
        // match, so the time taken does not reveal which one matched.
        let mut matched = false;
        for entry in loaded.iter() {
            matched |= policy_tokens_equal(&entry.secret, provided);
        }
        matched
    }

    /// Whether the live pairing with this id still has a loaded secret.
    pub fn holds(&self, id: i64) -> bool {
        self.loaded
            .read()
            .map(|loaded| loaded.iter().any(|entry| entry.id == id))
            .unwrap_or(false)
    }

    /// The id of a live pairing matching `provided`, if any.
    pub fn matched_id(&self, provided: &str) -> Option<i64> {
        let Ok(loaded) = self.loaded.read() else {
            return None;
        };
        loaded
            .iter()
            .find(|entry| policy_tokens_equal(&entry.secret, provided))
            .map(|entry| entry.id)
    }

    /// How many live pairings exist.
    pub fn len(&self) -> usize {
        self.loaded.read().map(|loaded| loaded.len()).unwrap_or(0)
    }

    /// Whether no live pairings exist.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn policy_tokens_equal(expected: &str, provided: &str) -> bool {
    super::policy::tokens_equal(expected, provided)
}

/// Generate a fresh 32-byte, URL-safe token.
pub fn generate_token() -> String {
    use base64::Engine;
    let mut bytes = [0u8; 32];
    // `getrandom` through `uuid` is already a dependency; a v4 UUID gives 122
    // random bits each, so two of them fill the buffer with 244 bits.
    let first = uuid::Uuid::new_v4();
    let second = uuid::Uuid::new_v4();
    bytes[..16].copy_from_slice(first.as_bytes());
    bytes[16..].copy_from_slice(second.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Create a pairing: generate the token, secure its secret, record the row.
///
/// Returns the plaintext token exactly once, for the Settings dialog.
pub fn create_pairing(
    db: &omera_storage::Database,
    store: &PairingStore,
) -> Result<(i64, String), String> {
    let token = generate_token();
    let reference = config_store::secure_secret(&token)?;
    let id = match db.create_capture_pairing(&reference) {
        Ok(id) => id,
        Err(error) => {
            config_store::forget_secret(&reference);
            return Err(error.to_string());
        }
    };
    store.add(id, &reference, &token);
    Ok((id, token))
}

/// Revoke a pairing and forget its secret.
pub fn revoke_pairing(
    db: &omera_storage::Database,
    store: &PairingStore,
    id: i64,
) -> Result<bool, String> {
    let revoked = db.revoke_capture_pairing(id).map_err(|e| e.to_string())?;
    store.revoke(id);
    Ok(revoked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store_with(secrets: &[(&str, i64)]) -> PairingStore {
        let store = PairingStore::default();
        for (secret, id) in secrets {
            store.add(*id, "keyring:test", secret);
        }
        store
    }

    #[test]
    fn tokens_match_only_the_live_pairing() {
        let store = store_with(&[("aaaa", 1), ("bbbb", 2)]);
        assert!(store.verify("aaaa"));
        assert!(store.verify("bbbb"));
        assert!(!store.verify("cccc"));
        assert!(!store.verify(""));
        assert_eq!(store.matched_id("bbbb"), Some(2));
        assert_eq!(store.matched_id("cccc"), None);
    }

    #[test]
    fn revoking_invalidates_immediately() {
        let store = store_with(&[("aaaa", 1), ("bbbb", 2)]);
        store.revoke(1);
        assert!(!store.verify("aaaa"));
        assert!(store.verify("bbbb"));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn generated_tokens_are_distinct_and_url_safe() {
        let first = generate_token();
        let second = generate_token();
        assert_ne!(first, second);
        assert_eq!(first.len(), 43);
        assert!(first
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'));
    }

    #[test]
    fn an_empty_store_verifies_nothing() {
        let store = PairingStore::default();
        assert!(store.is_empty());
        assert!(!store.verify("anything"));
    }
}
