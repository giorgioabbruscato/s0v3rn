//! Device push registration REST (FEAT-072 / ADR-003 / TASK-106).
//!
//! # Errors
//!
//! - Missing/invalid identity signature → `401`
//! - Foreign identity overwrite of another owner's `device_id` → `403`
//! - Rate exceeded (per device or per identity) → `429`
//! - Directory at capacity → `507`
//!
//! # Security
//!
//! Registrations must be Ed25519-signed by the owner `Sov_…` identity over
//! [`canonical_register_message`]. Push tokens are hashed in the signed envelope
//! (never logged). Wake-only dispatch rules (ADR-003) are unchanged.
//!
//! # Examples
//!
//! Sign `PUSH-REG|{owner}|{device_id}|{sha256(token)}|{provider}|{ts}|{nonce}`
//! and POST to `/api/v1/devices/push`. Unregister via `DELETE` with
//! `PUSH-UNREG|…` or DSAR erase (TASK-105).

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sovereign_crypto::{verifying_key_from_public_id, Identity};

use crate::abuse::{check_rate, peer_fingerprint};
use crate::access_log;
use crate::api::capability_auth::unix_now;
use crate::nonce_cache::NonceCache;
use crate::push::PushRegistration;
use crate::state::AppState;

/// Max |now − timestamp| for push signatures (seconds).
const PUSH_MAX_SKEW_SECS: u64 = 300;

/// Federation/push router.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/devices/push", post(register))
        .route("/api/v1/devices/push", delete(unregister))
}

#[derive(Deserialize)]
pub struct RegisterBody {
    device_id: String,
    push_token: String,
    #[serde(default = "default_provider")]
    provider: String,
    /// Owner `Sov_…` public id (required; bound by signature).
    #[serde(default)]
    owner_public_id: String,
    /// Unix seconds.
    #[serde(default)]
    timestamp: String,
    /// Unique nonce hex.
    #[serde(default)]
    nonce: String,
    /// Hex Ed25519 signature over [`canonical_register_message`].
    #[serde(default)]
    signature: String,
}

fn default_provider() -> String {
    "mock".into()
}

#[derive(Serialize)]
struct RegisterOut {
    ok: bool,
}

#[derive(Deserialize)]
pub struct UnregisterBody {
    device_id: String,
    owner_public_id: String,
    timestamp: String,
    nonce: String,
    signature: String,
}

#[derive(Serialize)]
struct UnregisterOut {
    ok: bool,
    removed: bool,
}

/// Canonical register message (push token hashed — never include raw token).
///
/// Format: `PUSH-REG|{owner}|{device_id}|{token_sha256_hex}|{provider}|{timestamp}|{nonce}`
pub fn canonical_register_message(
    owner_public_id: &str,
    device_id: &str,
    push_token: &str,
    provider: &str,
    timestamp: &str,
    nonce: &str,
) -> Vec<u8> {
    let token_hash = hex::encode(Sha256::digest(push_token.as_bytes()));
    format!(
        "PUSH-REG|{owner_public_id}|{device_id}|{token_hash}|{provider}|{timestamp}|{nonce}"
    )
    .into_bytes()
}

/// Canonical unregister message.
///
/// Format: `PUSH-UNREG|{owner}|{device_id}|{timestamp}|{nonce}`
pub fn canonical_unregister_message(
    owner_public_id: &str,
    device_id: &str,
    timestamp: &str,
    nonce: &str,
) -> Vec<u8> {
    format!("PUSH-UNREG|{owner_public_id}|{device_id}|{timestamp}|{nonce}").into_bytes()
}

/// Sign a register envelope (tests / clients).
pub fn sign_register(
    identity: &Identity,
    device_id: &str,
    push_token: &str,
    provider: &str,
    timestamp: &str,
    nonce: &str,
) -> String {
    let msg = canonical_register_message(
        identity.public_id(),
        device_id,
        push_token,
        provider,
        timestamp,
        nonce,
    );
    hex::encode(identity.sign(&msg))
}

/// Sign an unregister envelope (tests / clients).
pub fn sign_unregister(
    identity: &Identity,
    device_id: &str,
    timestamp: &str,
    nonce: &str,
) -> String {
    let msg =
        canonical_unregister_message(identity.public_id(), device_id, timestamp, nonce);
    hex::encode(identity.sign(&msg))
}

fn verify_owner_sig(
    owner_public_id: &str,
    message: &[u8],
    signature_hex: &str,
    timestamp: &str,
    nonce: &str,
    nonce_cache: &NonceCache,
    bucket: &str,
) -> Result<(), StatusCode> {
    if owner_public_id.is_empty() || signature_hex.is_empty() || timestamp.is_empty() || nonce.is_empty()
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let ts: u64 = timestamp.parse().map_err(|_| StatusCode::UNAUTHORIZED)?;
    let now = unix_now();
    let skew = if now >= ts { now - ts } else { ts - now };
    if skew > PUSH_MAX_SKEW_SECS {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if !nonce_cache.try_use(bucket, nonce, now, PUSH_MAX_SKEW_SECS * 2) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let vk = verifying_key_from_public_id(owner_public_id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig_bytes = hex::decode(signature_hex).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig: [u8; 64] = sig_bytes
        .as_slice()
        .try_into()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    Identity::verify_with_verifying_key(&vk, message, &sig).map_err(|_| StatusCode::UNAUTHORIZED)?;
    Ok(())
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterBody>,
) -> Result<Json<RegisterOut>, StatusCode> {
    if body.device_id.is_empty() || body.push_token.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let peer_dev = peer_fingerprint(None, &body.device_id);
    let peer_id = peer_fingerprint(None, &body.owner_public_id);
    // Per-device and per-identity buckets (TASK-082 / TASK-106).
    check_rate(
        &state,
        "push",
        &peer_dev,
        state.config.abuse.push_rate_per_min,
    )?;
    check_rate(
        &state,
        "push_id",
        &peer_id,
        state.config.abuse.push_rate_per_min,
    )?;

    let msg = canonical_register_message(
        &body.owner_public_id,
        &body.device_id,
        &body.push_token,
        &body.provider,
        &body.timestamp,
        &body.nonce,
    );
    verify_owner_sig(
        &body.owner_public_id,
        &msg,
        &body.signature,
        &body.timestamp,
        &body.nonce,
        &state.nonce_cache,
        &format!("push-reg:{}", body.owner_public_id),
    )?;

    // Never log push_token.
    match state.push.register(
        PushRegistration {
            device_id: body.device_id,
            push_token: body.push_token,
            provider: body.provider,
            owner_id: body.owner_public_id,
            registered_at: 0,
        },
        state.config.abuse.push_max_entries,
        state.config.abuse.push_ttl_secs,
    ) {
        Ok(()) => {
            access_log::audit("/api/v1/devices/push", "ok", &peer_dev);
            Ok(Json(RegisterOut { ok: true }))
        }
        Err(e) if e == "PUSH_CAPACITY" => {
            access_log::audit("/api/v1/devices/push", "capacity", &peer_dev);
            Err(StatusCode::INSUFFICIENT_STORAGE)
        }
        Err(e) if e == "PUSH_OWNER_MISMATCH" => {
            access_log::audit("/api/v1/devices/push", "owner_mismatch", &peer_dev);
            Err(StatusCode::FORBIDDEN)
        }
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

async fn unregister(
    State(state): State<AppState>,
    Json(body): Json<UnregisterBody>,
) -> Result<Json<UnregisterOut>, StatusCode> {
    if body.device_id.is_empty() || body.owner_public_id.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let peer = peer_fingerprint(None, &body.owner_public_id);
    check_rate(
        &state,
        "push_unreg",
        &peer,
        state.config.abuse.push_rate_per_min,
    )?;
    let msg = canonical_unregister_message(
        &body.owner_public_id,
        &body.device_id,
        &body.timestamp,
        &body.nonce,
    );
    verify_owner_sig(
        &body.owner_public_id,
        &msg,
        &body.signature,
        &body.timestamp,
        &body.nonce,
        &state.nonce_cache,
        &format!("push-unreg:{}", body.owner_public_id),
    )?;
    let removed = match state
        .push
        .unregister_device(&body.device_id, &body.owner_public_id)
    {
        Ok(r) => r,
        Err(e) if e == "PUSH_OWNER_MISMATCH" => return Err(StatusCode::FORBIDDEN),
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };
    access_log::audit("/api/v1/devices/push", "unreg", &peer);
    Ok(Json(UnregisterOut { ok: true, removed }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        AbuseConfig, CapabilityAuthConfig, Config, FederationConfig, GrpcTlsConfig, HttpConfig,
        IpfsConfig, NodeConfig, SwarmConfig,
    };
    use crate::db::Db;
    use crate::push::PushDirectory;
    use axum::body::Body;
    use axum::http::Request;
    use std::path::PathBuf;
    use std::sync::Arc;
    use tower::ServiceExt;

    fn app_with_abuse(abuse: AbuseConfig) -> axum::Router {
        let key = [42u8; 32];
        let config = Config {
            node: NodeConfig {
                id: "push-test".into(),
                bind_address: "127.0.0.1:0".into(),
                grpc_address: "127.0.0.1:0".into(),
                data_dir: PathBuf::from("/tmp"),
                db_key_hex: hex::encode(key),
                lab: true,
                capability_auth: CapabilityAuthConfig::default(),
                grpc_tls: GrpcTlsConfig::default(),
            },
            swarm: SwarmConfig {
                assignment: "hash-based".into(),
                rotation_hours: 24,
            },
            federation: FederationConfig::default(),
            ipfs: IpfsConfig::default(),
            abuse,
            http: HttpConfig::default(),
        };
        let state = AppState {
            config: Arc::new(config),
            db: Db::open_memory(key).unwrap(),
            push: Arc::new(PushDirectory::default()),
            nonce_cache: Arc::new(NonceCache::default()),
        };
        crate::api::router(state)
    }

    fn signed_reg(identity: &Identity, device_id: &str, token: &str, nonce: &str) -> String {
        let ts = unix_now().to_string();
        let sig = sign_register(identity, device_id, token, "mock", &ts, nonce);
        serde_json::json!({
            "device_id": device_id,
            "push_token": token,
            "provider": "mock",
            "owner_public_id": identity.public_id(),
            "timestamp": ts,
            "nonce": nonce,
            "signature": sig,
        })
        .to_string()
    }

    #[tokio::test]
    async fn unsigned_register_rejects() {
        let app = app_with_abuse(AbuseConfig::default());
        let body = serde_json::json!({
            "device_id": "d1",
            "push_token": "tok",
            "owner_public_id": "Sov_x",
        })
        .to_string();
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        // Missing signature fields → deserialize may fail (422) or 401; accept both auth failures.
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn signed_register_ok_foreign_overwrite_forbidden() {
        let app = app_with_abuse(AbuseConfig::default());
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(signed_reg(&alice, "shared-device", "tok-a", "n1")))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(signed_reg(&bob, "shared-device", "tok-b", "n2")))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);

        // Alice can refresh own token.
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(signed_reg(&alice, "shared-device", "tok-a2", "n3")))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // Signed unregister.
        let ts = unix_now().to_string();
        let sig = sign_unregister(&alice, "shared-device", &ts, "n-un");
        let un = serde_json::json!({
            "device_id": "shared-device",
            "owner_public_id": alice.public_id(),
            "timestamp": ts,
            "nonce": "n-un",
            "signature": sig,
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(un.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn flood_register_429() {
        let mut abuse = AbuseConfig::default();
        abuse.push_rate_per_min = 2;
        let app = app_with_abuse(abuse);
        let id = Identity::generate().unwrap();
        for i in 0..2 {
            let res = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/v1/devices/push")
                        .header("content-type", "application/json")
                        .body(Body::from(signed_reg(
                            &id,
                            &format!("d{i}"),
                            "tok",
                            &format!("n{i}"),
                        )))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
        }
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/devices/push")
                    .header("content-type", "application/json")
                    .body(Body::from(signed_reg(&id, "d-overflow", "tok", "n-x")))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    }
}
