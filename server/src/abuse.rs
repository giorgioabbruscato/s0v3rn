//! API abuse controls: rate limits, PoW verify, resource caps (TASK-082).
//!
//! # Security
//!
//! Never log ciphertext, tokens, or PoW nonces at info. Access audit uses
//! [`crate::access_log`].

use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use sovereign_crypto::pow::{PowChallenge, PowSolution, MIN_DIFFICULTY};

use crate::access_log;
use crate::config::AbuseConfig;
use crate::state::AppState;

/// Build a rate-limit bucket key from route class + peer/capability fingerprint.
pub fn rate_bucket(class: &str, peer: &str) -> String {
    format!("{class}:{peer}")
}

/// Fingerprint for rate buckets (capability id preferred; else opaque peer hint).
pub fn peer_fingerprint(capability_id: Option<&str>, peer_hint: &str) -> String {
    let raw = capability_id.unwrap_or(peer_hint);
    let dig = Sha256::digest(raw.as_bytes());
    hex::encode(&dig[..8])
}

/// Enforce fixed-window rate limit; on exceed logs and returns `429`.
pub fn check_rate(
    state: &AppState,
    class: &str,
    peer: &str,
    limit: i64,
) -> Result<(), StatusCode> {
    let bucket = rate_bucket(class, peer);
    match state.db.rate_allow(&bucket, limit, 60) {
        Ok(true) => Ok(()),
        Ok(false) => {
            access_log::audit(&format!("rate:{class}"), "rate_limited", peer);
            Err(StatusCode::TOO_MANY_REQUESTS)
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Clamp TTL into configured `[min, max]`.
pub fn clamp_ttl(ttl_secs: i64, cfg: &AbuseConfig) -> Result<i64, StatusCode> {
    if ttl_secs < cfg.ttl_min_secs || ttl_secs > cfg.ttl_max_secs {
        access_log::audit("messages/store", "ttl_out_of_range", "n/a");
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(ttl_secs)
}

/// Reject ciphertext larger than configured max (default 4 KiB).
pub fn check_ciphertext_len(len: usize, cfg: &AbuseConfig) -> Result<(), StatusCode> {
    if len == 0 || len > cfg.ciphertext_max_bytes {
        access_log::audit("messages/store", "ciphertext_size", "n/a");
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    Ok(())
}

/// Canonical PoW challenge bytes for a message store body.
pub fn message_pow_challenge(
    message_id: &str,
    swarm_id: &str,
    ciphertext_hex: &str,
) -> Result<PowChallenge, StatusCode> {
    let mut h = Sha256::new();
    h.update(message_id.as_bytes());
    h.update(b"|");
    h.update(swarm_id.as_bytes());
    h.update(b"|");
    h.update(ciphertext_hex.as_bytes());
    let dig = h.finalize();
    PowChallenge::new(dig.as_slice()).map_err(|_| StatusCode::BAD_REQUEST)
}

/// Verify attached PoW for message store. Difficulty must be ≥ server minimum.
pub fn verify_store_pow(
    message_id: &str,
    swarm_id: &str,
    ciphertext_hex: &str,
    nonce: u64,
    difficulty: u32,
    cfg: &AbuseConfig,
) -> Result<(), StatusCode> {
    if !cfg.pow_required {
        return Ok(());
    }
    let min = cfg.pow_min_difficulty.max(MIN_DIFFICULTY);
    if difficulty < min {
        access_log::audit("messages/store", "pow_difficulty", "n/a");
        return Err(StatusCode::BAD_REQUEST);
    }
    let challenge = message_pow_challenge(message_id, swarm_id, ciphertext_hex)?;
    if !PowSolution::from_nonce(nonce).verify(&challenge, difficulty) {
        access_log::audit("messages/store", "pow_invalid", "n/a");
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}

/// Solve PoW for tests / clients (uses configured minimum difficulty).
pub fn solve_store_pow(
    message_id: &str,
    swarm_id: &str,
    ciphertext_hex: &str,
    difficulty: u32,
) -> Result<u64, StatusCode> {
    let challenge = message_pow_challenge(message_id, swarm_id, ciphertext_hex)?;
    PowSolution::solve(&challenge, difficulty)
        .map(|s| s.nonce())
        .map_err(|_| StatusCode::BAD_REQUEST)
}
