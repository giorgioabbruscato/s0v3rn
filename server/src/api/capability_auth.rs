//! Capability-based REST authentication (TASK-078 / ADR §4.3).
//!
//! Clients prove Ed25519 key ownership via headers:
//! - `X-Sovereign-Capability-Id` — `Sov_…` public id (embeds verifying key)
//! - `X-Sovereign-Timestamp` — Unix seconds
//! - `X-Sovereign-Nonce` — unique hex nonce (replay window)
//! - `X-Sovereign-Signature` — hex Ed25519 signature over the canonical envelope
//!
//! Canonical bytes (UTF-8):
//! `METHOD|path|body_sha256_hex|timestamp|nonce`
//!
//! # Errors
//!
//! Missing / invalid / skewed / replayed signatures → HTTP `401`. Never log
//! private keys, signatures, or nonces at info level.
//!
//! # Security
//!
//! Health (`GET /health`) stays outside this layer. When
//! `capability_auth.require` is false (lab only), the middleware is a no-op.
//! Non-lab profiles must set `require = true` (enforced at config load).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::body::{to_bytes, Body};
use axum::extract::State;
use axum::http::{header::HeaderName, Request, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};
use sovereign_crypto::{verifying_key_from_public_id, Identity};

use crate::nonce_cache::NonceCache;
use crate::state::AppState;

/// Header carrying the caller's `Sov_…` public id.
pub static HDR_CAPABILITY_ID: HeaderName = HeaderName::from_static("x-sovereign-capability-id");
/// Unix-seconds timestamp included in the signed envelope.
pub static HDR_TIMESTAMP: HeaderName = HeaderName::from_static("x-sovereign-timestamp");
/// Unique nonce (hex) included in the signed envelope.
pub static HDR_NONCE: HeaderName = HeaderName::from_static("x-sovereign-nonce");
/// Hex-encoded Ed25519 signature (64 bytes).
pub static HDR_SIGNATURE: HeaderName = HeaderName::from_static("x-sovereign-signature");

/// Max request body buffered for hashing (1 MiB).
const BODY_LIMIT: usize = 1024 * 1024;

/// Build canonical signing bytes for a capability envelope.
///
/// # Examples
///
/// ```
/// use server::api::capability_auth::canonical_message;
/// let msg = canonical_message("POST", "/api/v1/swarm/rotate", "ab", "1700000000", "n1");
/// assert_eq!(msg, b"POST|/api/v1/swarm/rotate|ab|1700000000|n1");
/// ```
pub fn canonical_message(
    method: &str,
    path: &str,
    body_sha256_hex: &str,
    timestamp: &str,
    nonce: &str,
) -> Vec<u8> {
    format!("{method}|{path}|{body_sha256_hex}|{timestamp}|{nonce}").into_bytes()
}

/// SHA-256 hex of `body`.
pub fn body_hash_hex(body: &[u8]) -> String {
    let dig = Sha256::digest(body);
    hex::encode(dig)
}

/// Current Unix time in seconds.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Verify capability headers against method/path/body.
///
/// Returns the verified public id on success.
pub fn verify_capability(
    method: &str,
    path: &str,
    body: &[u8],
    capability_id: &str,
    timestamp: &str,
    nonce: &str,
    signature_hex: &str,
    now: u64,
    max_skew_secs: u64,
    nonce_cache: &NonceCache,
) -> Result<String, StatusCode> {
    if capability_id.is_empty() || timestamp.is_empty() || nonce.is_empty() || signature_hex.is_empty()
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let ts: u64 = timestamp.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;
    let skew = if now >= ts { now - ts } else { ts - now };
    if skew > max_skew_secs {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !nonce_cache.try_use(capability_id, nonce, now, max_skew_secs.saturating_mul(2)) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let vk = verifying_key_from_public_id(capability_id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig_bytes = hex::decode(signature_hex).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig: [u8; 64] = sig_bytes
        .as_slice()
        .try_into()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    let msg = canonical_message(method, path, &body_hash_hex(body), timestamp, nonce);
    Identity::verify_with_verifying_key(&vk, &msg, &sig).map_err(|_| StatusCode::UNAUTHORIZED)?;
    Ok(capability_id.to_string())
}

/// Sign a capability envelope with a local [`Identity`] (tests / clients).
pub fn sign_capability(
    identity: &Identity,
    method: &str,
    path: &str,
    body: &[u8],
    timestamp: &str,
    nonce: &str,
) -> String {
    let msg = canonical_message(method, path, &body_hash_hex(body), timestamp, nonce);
    hex::encode(identity.sign(&msg))
}

/// Axum middleware: enforce capability auth when configured.
pub async fn capability_middleware(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    if !state.config.node.capability_auth.require {
        return Ok(next.run(req).await);
    }

    let method = req.method().as_str().to_owned();
    let path = req.uri().path().to_owned();
    let headers = req.headers().clone();
    let capability_id = header_str(&headers, &HDR_CAPABILITY_ID).unwrap_or("");
    let timestamp = header_str(&headers, &HDR_TIMESTAMP).unwrap_or("");
    let nonce = header_str(&headers, &HDR_NONCE).unwrap_or("");
    let signature = header_str(&headers, &HDR_SIGNATURE).unwrap_or("");

    let (parts, body) = req.into_parts();
    let bytes = to_bytes(body, BODY_LIMIT)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;

    let max_skew = state.config.node.capability_auth.max_skew_secs.max(1);
    let id = verify_capability(
        &method,
        &path,
        &bytes,
        capability_id,
        timestamp,
        nonce,
        signature,
        unix_now(),
        max_skew,
        &state.nonce_cache,
    )?;

    let mut req = Request::from_parts(parts, Body::from(bytes));
    req.extensions_mut().insert(VerifiedCapability { public_id: id });
    Ok(next.run(req).await)
}

/// Capability identity verified by middleware (available to handlers).
#[derive(Clone, Debug)]
pub struct VerifiedCapability {
    /// Caller's `Sov_…` public id.
    pub public_id: String,
}

/// Read a header as UTF-8 (used by message BOLA when middleware is lab-off).
pub fn header_str<'a>(
    headers: &'a axum::http::HeaderMap,
    name: &HeaderName,
) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

/// Helper duration for tests.
#[allow(dead_code)]
pub fn skew_window(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_format_stable() {
        assert_eq!(
            canonical_message("GET", "/api/v1/x", "00", "1", "n"),
            b"GET|/api/v1/x|00|1|n"
        );
    }

    #[test]
    fn valid_signature_accepts() {
        let id = Identity::generate().unwrap();
        let body = br#"{"sovereign_id":"x"}"#;
        let ts = unix_now().to_string();
        let nonce = "aabbccdd";
        let sig = sign_capability(&id, "POST", "/api/v1/swarm/rotate", body, &ts, nonce);
        let cache = NonceCache::default();
        let got = verify_capability(
            "POST",
            "/api/v1/swarm/rotate",
            body,
            id.public_id(),
            &ts,
            nonce,
            &sig,
            unix_now(),
            300,
            &cache,
        )
        .unwrap();
        assert_eq!(got, id.public_id());
    }

    #[test]
    fn missing_signature_rejects() {
        let cache = NonceCache::default();
        let err = verify_capability(
            "POST",
            "/p",
            b"",
            "Sov_x",
            "1",
            "n",
            "",
            1,
            300,
            &cache,
        )
        .unwrap_err();
        assert_eq!(err, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn skew_rejects() {
        let id = Identity::generate().unwrap();
        let ts = "1";
        let nonce = "n1";
        let sig = sign_capability(&id, "GET", "/p", b"", ts, nonce);
        let cache = NonceCache::default();
        let err = verify_capability(
            "GET",
            "/p",
            b"",
            id.public_id(),
            ts,
            nonce,
            &sig,
            10_000,
            60,
            &cache,
        )
        .unwrap_err();
        assert_eq!(err, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn nonce_replay_rejects() {
        let id = Identity::generate().unwrap();
        let body = b"hi";
        let ts = unix_now().to_string();
        let nonce = "replay-me";
        let sig = sign_capability(&id, "POST", "/p", body, &ts, nonce);
        let cache = NonceCache::default();
        verify_capability(
            "POST",
            "/p",
            body,
            id.public_id(),
            &ts,
            nonce,
            &sig,
            unix_now(),
            300,
            &cache,
        )
        .unwrap();
        let err = verify_capability(
            "POST",
            "/p",
            body,
            id.public_id(),
            &ts,
            nonce,
            &sig,
            unix_now(),
            300,
            &cache,
        )
        .unwrap_err();
        assert_eq!(err, StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn wrong_key_rejects() {
        let signer = Identity::generate().unwrap();
        let other = Identity::generate().unwrap();
        let body = b"x";
        let ts = unix_now().to_string();
        let nonce = "n2";
        let sig = sign_capability(&signer, "POST", "/p", body, &ts, nonce);
        let cache = NonceCache::default();
        let err = verify_capability(
            "POST",
            "/p",
            body,
            other.public_id(),
            &ts,
            nonce,
            &sig,
            unix_now(),
            300,
            &cache,
        )
        .unwrap_err();
        assert_eq!(err, StatusCode::UNAUTHORIZED);
    }
}
