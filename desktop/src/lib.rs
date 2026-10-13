//! SovereignChat desktop helpers (FEAT-057).
//!
//! Cryptography stays in [`sovereign_crypto`]. Persistence uses
//! [`sovereign_storage::IdentityKeyStore`] (OS keychain via [`OsKeyringStore`]).
//! Full Tauri webview shell is scaffolded under `desktop/` (UI + `tauri.conf.json`);
//! this crate provides testable identity + local-node chat smoke without requiring
//! a WebKit build on CI.

#![deny(missing_docs)]

use sovereign_crypto::{Identity, SealedIdentity};
use sovereign_storage::{IdentityKeyStore, MemoryIdentityStore, OsKeyringStore, StorageError};

/// Desktop identity errors (safe messages; never PIN/blob hex).
#[derive(Debug, thiserror::Error)]
pub enum DesktopError {
    /// Keystore / keychain backend failure.
    #[error("Keystore unavailable")]
    Backend,
    /// No saved identity.
    #[error("No saved identity")]
    NotFound,
    /// Unlock / AEAD failed.
    #[error("Unlock failed")]
    AeadFailed,
    /// Network / node smoke failed.
    #[error("Node unreachable")]
    Node,
    /// Corrupt sealed blob.
    #[error("Corrupt identity")]
    Corrupt,
}

impl From<StorageError> for DesktopError {
    fn from(e: StorageError) -> Self {
        match e {
            StorageError::NotFound => DesktopError::NotFound,
            StorageError::Backend => DesktopError::Backend,
            StorageError::CorruptBlob => DesktopError::Corrupt,
            _ => DesktopError::Backend,
        }
    }
}

/// Create sealed identity and persist via `store`.
pub fn create_and_persist(
    store: &dyn IdentityKeyStore,
    pin: &str,
) -> Result<(String, SealedIdentity), DesktopError> {
    if pin.len() < 4 {
        return Err(DesktopError::AeadFailed);
    }
    let id = Identity::generate().map_err(|_| DesktopError::Backend)?;
    let public_id = id.public_id().to_string();
    let sealed = id.seal_with_pin(pin).map_err(|_| DesktopError::AeadFailed)?;
    store.save(&public_id, &sealed)?;
    Ok((public_id, sealed))
}

/// Load + unseal from store (app restart path).
pub fn restore(
    store: &dyn IdentityKeyStore,
    public_id: &str,
    pin: &str,
) -> Result<String, DesktopError> {
    let sealed = store.load(public_id)?;
    let id = Identity::unseal_with_pin(&sealed, pin).map_err(|_| DesktopError::AeadFailed)?;
    Ok(id.public_id().to_string())
}

/// Production OS keychain store (ADR-001).
pub fn os_keychain_store() -> OsKeyringStore {
    OsKeyringStore::new()
}

/// In-memory store for unit tests / CI without keychain prompts.
pub fn memory_store() -> MemoryIdentityStore {
    MemoryIdentityStore::default()
}

/// Local-node chat smoke (ciphertext only; no PII logs).
pub mod chat_smoke {
    use super::DesktopError;

    /// Default local node URL.
    pub fn default_node_url() -> String {
        std::env::var("SOVEREIGN_NODE_URL").unwrap_or_else(|_| "http://127.0.0.1:8443".into())
    }

    /// GET /health
    pub async fn health(base: &str) -> Result<bool, DesktopError> {
        let url = format!("{}/health", base.trim_end_matches('/'));
        let res = reqwest::Client::new()
            .get(&url)
            .send()
            .await
            .map_err(|_| DesktopError::Node)?;
        Ok(res.status().is_success())
    }

    /// POST ciphertext then GET by swarm; returns whether round-trip matched.
    pub async fn ciphertext_roundtrip(base: &str, cipher: &[u8]) -> Result<bool, DesktopError> {
        let base = base.trim_end_matches('/');
        let client = reqwest::Client::new();
        let mid = format!("desk-{}", hex::encode(&cipher[..cipher.len().min(4)]));
        let body = serde_json::json!({
            "message_id": mid,
            "swarm_id": "desktop-smoke",
            "ciphertext_hex": hex::encode(cipher),
            "ttl_secs": 60,
        });
        let post = client
            .post(format!("{base}/api/v1/messages"))
            .json(&body)
            .send()
            .await
            .map_err(|_| DesktopError::Node)?;
        if !post.status().is_success() {
            return Err(DesktopError::Node);
        }
        let get = client
            .get(format!("{base}/api/v1/messages/by-swarm/desktop-smoke"))
            .send()
            .await
            .map_err(|_| DesktopError::Node)?;
        let v: serde_json::Value = get.json().await.map_err(|_| DesktopError::Node)?;
        let arr = v.as_array().ok_or(DesktopError::Node)?;
        let want = hex::encode(cipher);
        Ok(arr.iter().any(|m| m.get("ciphertext_hex").and_then(|x| x.as_str()) == Some(want.as_str())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_persist_restore_memory() {
        let store = memory_store();
        let (pid, _) = create_and_persist(&store, "1234").unwrap();
        assert!(pid.starts_with("Sov_"));
        let again = restore(&store, &pid, "1234").unwrap();
        assert_eq!(again, pid);
        assert!(matches!(
            restore(&store, &pid, "bad"),
            Err(DesktopError::AeadFailed)
        ));
    }
}
