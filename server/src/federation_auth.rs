//! Federation peer signed-challenge helpers (TASK-085).
//!
//! Canonical UTF-8 messages (never log signatures or signing keys):
//! - Handshake req:  `FED-HS|{peer_server}|{timestamp}|{nonce}|{dpa}`
//! - Handshake ack:  `FED-HS-ACK|{peer_server}|{ok}|{reputation}|{timestamp}|{nonce}`
//! - Lookup reply:   `FED-LOOKUP|{sovereign_id}|{home_server}|{timestamp}|{nonce}`
//! - Relay ack:      `FED-RELAY|{peer_server}|{relayed}|{message_id}|{timestamp}|{nonce}`

use std::time::{SystemTime, UNIX_EPOCH};

use sovereign_crypto::Identity;

use crate::config::FederationConfig;
use crate::nonce_cache::NonceCache;

/// Max |now − timestamp| skew for federation signatures (seconds).
pub const FED_MAX_SKEW_SECS: u64 = 300;

/// Build this node's federation signing identity from config.
///
/// # Errors
///
/// Returns `None` if `signing_key_hex` is missing or not 32-byte hex.
pub fn local_identity(cfg: &FederationConfig) -> Option<Identity> {
    let bytes = hex::decode(cfg.signing_key_hex.trim()).ok()?;
    if bytes.len() != 32 {
        return None;
    }
    Identity::from_master_entropy(&bytes).ok()
}

/// Current Unix seconds.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn check_skew(ts: u64, now: u64) -> bool {
    let skew = if now >= ts { now - ts } else { ts - now };
    skew <= FED_MAX_SKEW_SECS
}

/// Canonical handshake request bytes.
pub fn handshake_req_message(peer_server: &str, timestamp: &str, nonce: &str, dpa: bool) -> Vec<u8> {
    let dpa_s = if dpa { "1" } else { "0" };
    format!("FED-HS|{peer_server}|{timestamp}|{nonce}|{dpa_s}").into_bytes()
}

/// Canonical handshake ack bytes.
pub fn handshake_ack_message(
    peer_server: &str,
    ok: bool,
    reputation: f64,
    timestamp: &str,
    nonce: &str,
) -> Vec<u8> {
    let ok_s = if ok { "1" } else { "0" };
    format!("FED-HS-ACK|{peer_server}|{ok_s}|{reputation}|{timestamp}|{nonce}").into_bytes()
}

/// Canonical lookup reply bytes.
pub fn lookup_message(sovereign_id: &str, home_server: &str, timestamp: &str, nonce: &str) -> Vec<u8> {
    format!("FED-LOOKUP|{sovereign_id}|{home_server}|{timestamp}|{nonce}").into_bytes()
}

/// Canonical relay ack bytes.
pub fn relay_ack_message(
    peer_server: &str,
    relayed: bool,
    message_id: &str,
    timestamp: &str,
    nonce: &str,
) -> Vec<u8> {
    let r = if relayed { "1" } else { "0" };
    format!("FED-RELAY|{peer_server}|{r}|{message_id}|{timestamp}|{nonce}").into_bytes()
}

/// Sign with local identity; returns hex signature.
pub fn sign_hex(identity: &Identity, message: &[u8]) -> String {
    hex::encode(identity.sign(message))
}

/// Verify hex Ed25519 signature with enrolled key for `node_id`.
pub fn verify_enrolled(
    cfg: &FederationConfig,
    node_id: &str,
    message: &[u8],
    signature_hex: &str,
) -> bool {
    let Some(vk) = cfg.verifying_key(node_id) else {
        return false;
    };
    let Ok(sig_bytes) = hex::decode(signature_hex.trim()) else {
        return false;
    };
    if sig_bytes.len() != 64 {
        return false;
    }
    let mut sig = [0u8; 64];
    sig.copy_from_slice(&sig_bytes);
    Identity::verify_with_verifying_key(&vk, message, &sig).is_ok()
}

/// Verify timestamp skew + nonce replay for federation messages.
pub fn accept_fresh(
    timestamp: &str,
    nonce: &str,
    nonce_cache: &NonceCache,
    bucket: &str,
) -> bool {
    if timestamp.is_empty() || nonce.is_empty() {
        return false;
    }
    let Ok(ts) = timestamp.parse::<u64>() else {
        return false;
    };
    let now = unix_now();
    if !check_skew(ts, now) {
        return false;
    }
    nonce_cache.try_use(bucket, nonce, now, FED_MAX_SKEW_SECS * 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn roundtrip_handshake_sign_verify() {
        let seed = [7u8; 32];
        let id = Identity::from_master_entropy(&seed).unwrap();
        let mut peer_keys = HashMap::new();
        peer_keys.insert("node-a".into(), hex::encode(id.verifying_key_bytes()));
        let cfg = FederationConfig {
            peer_keys,
            signing_key_hex: hex::encode(seed),
            ..Default::default()
        };
        let msg = handshake_req_message("node-a", "1700000000", "n1", true);
        let sig = sign_hex(&id, &msg);
        assert!(verify_enrolled(&cfg, "node-a", &msg, &sig));
        assert!(!verify_enrolled(&cfg, "node-a", &msg, "00"));
    }
}
