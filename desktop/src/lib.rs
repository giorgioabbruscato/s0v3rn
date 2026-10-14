//! SovereignChat desktop helpers (FEAT-057).
//!
//! Cryptography stays in [`sovereign_crypto`]. Persistence uses
//! [`sovereign_storage::IdentityKeyStore`] (OS keychain via [`OsKeyringStore`]).
//! Tauri WebView host lives in `desktop/src-tauri` (FEAT-069). This crate provides
//! identity helpers + Wave A [`wave_a::Shell`] for headless CI without WebKit.

#![deny(missing_docs)]

use sovereign_crypto::{Identity, SealedIdentity};
use sovereign_storage::{IdentityKeyStore, OsKeyringStore, StorageError};

pub use sovereign_storage::MemoryIdentityStore;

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
    /// Double Ratchet session missing (X3DH / establish required).
    #[error("Session missing — resync required")]
    SessionMissing,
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

/// Wave A desktop UI shell (FEAT-076) — Rust state + thin HTML snapshot.
///
/// GUI invoke bridge: `sovereign-desktop-tauri` (FEAT-069). Headless CI uses this
/// module + `sovereign-desktop-smoke` without WebKit.
pub mod wave_a;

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

    #[test]
    fn wave_a_conversation_index_and_wake_only() {
        let mut idx = wave_a::ConversationIndex::default();
        idx.upsert(wave_a::ConversationRow {
            id: "c1".into(),
            title: "Bob".into(),
            peer_or_group_id: "Sov_bob".into(),
            unread: 1,
        });
        idx.upsert(wave_a::ConversationRow {
            id: "c2".into(),
            title: "Alice".into(),
            peer_or_group_id: "Sov_alice".into(),
            unread: 0,
        });
        let list = idx.list();
        assert_eq!(list[0].title, "Alice");
        assert_eq!(list[1].unread, 1);

        assert!(wave_a::wake_only_payload_ok(&["type", "device_hint"]));
        assert!(!wave_a::wake_only_payload_ok(&["body", "type"]));
        assert_eq!(wave_a::local_notify_body(), "New message");

        assert!(wave_a::parse_node_url("https://node.example:8443", false).is_ok());
        assert!(wave_a::parse_node_url("http://127.0.0.1:8443", false).is_ok());
        assert!(wave_a::parse_node_url("http://evil.example", false).is_err());
    }

    #[test]
    fn wave_a_shell_list_thread_settings_invite() {
        let mut shell = wave_a::Shell::new("Sov_desk");
        assert_eq!(shell.screen(), wave_a::Screen::List);
        assert!(shell.conversations().is_empty());

        let cid = shell.add_contact("Sov_bob").unwrap();
        assert_eq!(cid, "c-Sov_bob");
        assert_eq!(shell.conversations().len(), 1);

        shell.ensure_local_session(&cid).unwrap();
        shell.open_thread(&cid).unwrap();
        assert_eq!(shell.screen(), wave_a::Screen::Thread);
        let sent = shell.send_text("hello").unwrap();
        assert_eq!(sent.plaintext.as_deref(), Some("hello"));
        assert_eq!(sent.status, wave_a::DeliveryStatus::Sent);
        assert!(sent.ciphertext.starts_with(sovereign_crypto::RATCHET_WIRE_MAGIC));
        assert_ne!(sent.ciphertext, b"hello");

        let root = shell.session_root(&cid).unwrap();
        let peer_ct = wave_a::seal_as_peer(root, b"from-bob").unwrap();
        let inbound = shell.receive_ciphertext(&cid, &peer_ct).unwrap();
        assert_eq!(inbound.plaintext.as_deref(), Some("from-bob"));

        shell.mark_delivered(&sent.id);
        assert_eq!(
            shell.active_messages()[0].status,
            wave_a::DeliveryStatus::Delivered
        );

        shell.show_settings();
        assert_eq!(shell.screen(), wave_a::Screen::Settings);
        shell
            .set_node_url("https://node.example:8443", false)
            .unwrap();
        assert_eq!(shell.node_url(), "https://node.example:8443");

        shell.show_invite();
        assert_eq!(shell.screen(), wave_a::Screen::Invite);
        assert!(shell.render_html_snapshot().contains(r#"id="nav-settings""#));
        assert!(shell
            .render_html_snapshot()
            .contains(r#"data-testid="conversation-list""#));
        assert!(shell
            .render_html_snapshot()
            .contains(r#"data-testid="node-settings""#));
        assert!(shell
            .render_html_snapshot()
            .contains(r#"data-testid="thread-screen""#));
    }

    #[test]
    fn wave_a_shell_outbox_mute_and_wake_notify() {
        let mut shell = wave_a::Shell::new("Sov_desk");
        let cid = shell.add_contact("Sov_carol").unwrap();
        shell.ensure_local_session(&cid).unwrap();
        shell.open_thread(&cid).unwrap();
        shell.set_online(false);
        let queued = shell.send_text("later").unwrap();
        assert_eq!(queued.status, wave_a::DeliveryStatus::Pending);

        shell.set_online(true);
        assert_eq!(shell.flush_outbox(), 1);
        assert_eq!(
            shell.active_messages()[0].status,
            wave_a::DeliveryStatus::Sent
        );

        assert!(shell.notification_for(&cid).is_some());
        shell.mute(&cid);
        assert!(shell.notification_for(&cid).is_none());
        let (_t, body) = wave_a::Shell::new("Sov_x")
            .notification_for("any")
            .unwrap();
        assert_eq!(body, "New message");
        assert!(!body.contains("later"));
    }

    #[test]
    fn wave_a_shell_block_rejects_add() {
        let mut shell = wave_a::Shell::new("Sov_desk");
        shell.block("Sov_spam");
        assert!(shell.add_contact("Sov_spam").is_err());
    }

    #[test]
    fn wave_a_index_html_has_shell_hooks() {
        let html = include_str!("../ui/index.html");
        for needle in [
            r#"data-testid="conversation-list""#,
            r#"data-testid="thread-screen""#,
            r#"data-testid="node-settings""#,
            r#"data-testid="invite-share""#,
            r#"id="composer-field""#,
            r#"id="node-url-field""#,
            "FEAT-076",
            "FEAT-069",
            "ADR-003",
            r#"data-testid="bridge-status""#,
            "__TAURI__",
        ] {
            assert!(
                html.contains(needle),
                "desktop/index.html missing {needle}"
            );
        }
        // Thin UI must not claim JS crypto.
        assert!(!html.to_lowercase().contains("subtlecrypto"));
        assert!(!html.contains("crypto.subtle"));
    }
}
