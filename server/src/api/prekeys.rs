//! Pre-key management REST API (TASK-081 / SC-CRIT-002).
//!
//! # Errors
//!
//! - Missing/invalid upload `signature` → `401`
//! - `identity_key` / `sovereign_id` mismatch → `401`
//! - Malformed bundle → `400`
//! - Rate exceeded → `429`
//!
//! # Security
//!
//! Uploads must be Ed25519-signed by the bundle identity key over
//! [`canonical_upload_message`]. `consume_opk_id` is ignored unless the upload
//! signature verifies (unsigned consume cannot poison OPKs). Never log
//! signatures or key material.
//!
//! # Examples
//!
//! Sign `UPLOAD|{sovereign_id}|{sha256(bundle_json)}|{opk_or_-}` with the
//! identity key, set `signature` hex on `POST /api/v1/prekeys/upload`.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sovereign_crypto::{verifying_key_from_public_id, Identity};

use crate::abuse::{check_rate, peer_fingerprint};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/prekeys/{sovereign_id}", get(download))
        .route("/api/v1/prekeys/upload", post(upload))
}

#[derive(Deserialize)]
pub struct UploadBody {
    sovereign_id: String,
    /// PreKeyBundle JSON (clients also verify SPK signatures locally).
    bundle: Value,
    /// Hex Ed25519 signature over [`canonical_upload_message`] by identity key.
    signature: String,
    /// Optional OPK id to mark consumed (only after signature verifies).
    consume_opk_id: Option<u32>,
}

/// Canonical bytes for Phase-4-style prekey upload proof.
///
/// Format: `UPLOAD|{sovereign_id}|{bundle_sha256_hex}|{consume_opk_id|-}`.
pub fn canonical_upload_message(
    sovereign_id: &str,
    bundle_sha256_hex: &str,
    consume_opk_id: Option<u32>,
) -> Vec<u8> {
    let opk = consume_opk_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| "-".to_string());
    format!("UPLOAD|{sovereign_id}|{bundle_sha256_hex}|{opk}").into_bytes()
}

/// SHA-256 hex of stable JSON serialization of `bundle`.
pub fn bundle_hash_hex(bundle: &Value) -> Result<String, StatusCode> {
    let bytes = serde_json::to_vec(bundle).map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(hex::encode(Sha256::digest(bytes)))
}

fn parse_identity_key(bundle: &Value) -> Result<[u8; 32], StatusCode> {
    let ik = bundle
        .get("identity_key")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?;
    let bytes = hex::decode(ik).map_err(|_| StatusCode::BAD_REQUEST)?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| StatusCode::BAD_REQUEST)
}

/// Verify upload signature and identity ↔ sovereign_id binding.
pub fn verify_upload_signature(
    sovereign_id: &str,
    bundle: &Value,
    signature_hex: &str,
    consume_opk_id: Option<u32>,
) -> Result<[u8; 32], StatusCode> {
    if signature_hex.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let identity_key = parse_identity_key(bundle)?;
    let expected = verifying_key_from_public_id(sovereign_id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    if identity_key != expected {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let hash = bundle_hash_hex(bundle)?;
    let msg = canonical_upload_message(sovereign_id, &hash, consume_opk_id);
    let sig_bytes = hex::decode(signature_hex).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig: [u8; 64] = sig_bytes
        .as_slice()
        .try_into()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    Identity::verify_with_verifying_key(&identity_key, &msg, &sig)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    Ok(identity_key)
}

fn existing_identity_matches(stored_bundle: &[u8], identity_key: &[u8; 32]) -> bool {
    let Ok(v) = serde_json::from_slice::<Value>(stored_bundle) else {
        return false;
    };
    match parse_identity_key(&v) {
        Ok(prev) => prev == *identity_key,
        Err(_) => false,
    }
}

async fn upload(
    State(state): State<AppState>,
    Json(body): Json<UploadBody>,
) -> Result<StatusCode, StatusCode> {
    let peer = peer_fingerprint(Some(&body.sovereign_id), "prekey-up");
    check_rate(
        &state,
        "prekey_up",
        &peer,
        state.config.abuse.prekey_rate_per_min,
    )?;
    // Secondary bucket by sovereign_id (legacy TASK-039 shape).
    rate(&state, &format!("up:{}", body.sovereign_id))?;
    if body.bundle.get("identity_key").is_none() || body.bundle.get("signed_pre_keys").is_none() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let identity_key = verify_upload_signature(
        &body.sovereign_id,
        &body.bundle,
        &body.signature,
        body.consume_opk_id,
    )?;
    // Registration binding: replace only if prior bundle shares the same identity key.
    if let Ok(existing) = state.db.get_prekeys(&body.sovereign_id) {
        if !existing_identity_matches(&existing, &identity_key) {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }
    let bytes = serde_json::to_vec(&body.bundle).map_err(|_| StatusCode::BAD_REQUEST)?;
    state
        .db
        .put_prekeys(&body.sovereign_id, &bytes)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // consume_opk_id only honored after identity-signed upload verified above.
    if let Some(opk) = body.consume_opk_id {
        let _ = state.db.consume_opk(&body.sovereign_id, opk);
    }
    Ok(StatusCode::CREATED)
}

async fn download(
    State(state): State<AppState>,
    Path(sovereign_id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let peer = peer_fingerprint(Some(&sovereign_id), "prekey-dl");
    check_rate(
        &state,
        "prekey_dl",
        &peer,
        state.config.abuse.prekey_rate_per_min,
    )?;
    rate(&state, &format!("dl:{sovereign_id}"))?;
    let bytes = state
        .db
        .get_prekeys(&sovereign_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(v))
}

fn rate(state: &AppState, bucket: &str) -> Result<(), StatusCode> {
    // 100 requests / minute per bucket (IP-equivalent identity key).
    match state.db.rate_allow(bucket, 100, 60) {
        Ok(true) => Ok(()),
        Ok(false) => Err(StatusCode::TOO_MANY_REQUESTS),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    use crate::config::{
        CapabilityAuthConfig, Config, FederationConfig, GrpcTlsConfig, IpfsConfig, NodeConfig,
        SwarmConfig,
    };
    use crate::db::Db;
    use crate::nonce_cache::NonceCache;
    use crate::push::PushDirectory;
    use std::path::PathBuf;
    use std::sync::Arc;

    fn test_router() -> axum::Router {
        let key = [17u8; 32];
        let db = Db::open_memory(key).expect("db");
        let config = Config {
            node: NodeConfig {
                id: "prekey-test".into(),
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
            federation: FederationConfig {
            enabled: false,
            peers: vec![],
            ..Default::default()
        },
            ipfs: IpfsConfig::default(),
            abuse: crate::config::AbuseConfig::default(),
            http: crate::config::HttpConfig::default(),
        };
        let state = AppState {
            config: Arc::new(config),
            db,
            push: Arc::new(PushDirectory::default()),
            nonce_cache: Arc::new(NonceCache::default()),
        };
        crate::api::router(state)
    }

    fn signed_upload(identity: &Identity, consume_opk_id: Option<u32>) -> (String, String) {
        let bundle = serde_json::json!({
            "identity_key": hex::encode(identity.verifying_key_bytes()),
            "signed_pre_keys": [{"id": 1, "public": "00", "signature": "11"}],
        });
        let hash = bundle_hash_hex(&bundle).unwrap();
        let msg = canonical_upload_message(identity.public_id(), &hash, consume_opk_id);
        let sig = hex::encode(identity.sign(&msg));
        let body = serde_json::json!({
            "sovereign_id": identity.public_id(),
            "bundle": bundle,
            "signature": sig,
            "consume_opk_id": consume_opk_id,
        });
        (body.to_string(), identity.public_id().to_string())
    }

    #[test]
    fn canonical_format_stable() {
        assert_eq!(
            canonical_upload_message("Sov_x", "ab", None),
            b"UPLOAD|Sov_x|ab|-"
        );
        assert_eq!(
            canonical_upload_message("Sov_x", "ab", Some(7)),
            b"UPLOAD|Sov_x|ab|7"
        );
    }

    #[tokio::test]
    async fn forged_upload_rejects_signed_accepts() {
        let app = test_router();
        let victim = Identity::generate().unwrap();
        let attacker = Identity::generate().unwrap();

        // Attacker forges victim sovereign_id with attacker's signature → 401
        let bundle = serde_json::json!({
            "identity_key": hex::encode(victim.verifying_key_bytes()),
            "signed_pre_keys": [{"id": 1}],
        });
        let hash = bundle_hash_hex(&bundle).unwrap();
        let msg = canonical_upload_message(victim.public_id(), &hash, None);
        let forged = serde_json::json!({
            "sovereign_id": victim.public_id(),
            "bundle": bundle,
            "signature": hex::encode(attacker.sign(&msg)),
        })
        .to_string();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(forged))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // Missing signature → 401 (serde fails or empty — both reject)
        let unsigned = serde_json::json!({
            "sovereign_id": victim.public_id(),
            "bundle": {
                "identity_key": hex::encode(victim.verifying_key_bytes()),
                "signed_pre_keys": [{"id": 1}],
            },
            "signature": "",
        })
        .to_string();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(unsigned))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // Valid signed upload → 201
        let (body, sid) = signed_upload(&victim, None);
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let res = app
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/prekeys/{sid}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn unsigned_consume_opk_rejected() {
        let app = test_router();
        let id = Identity::generate().unwrap();
        // First establish a valid bundle
        let (body, _) = signed_upload(&id, None);
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        // Consume without valid signature → 401 (not honored)
        let poison = serde_json::json!({
            "sovereign_id": id.public_id(),
            "bundle": {
                "identity_key": hex::encode(id.verifying_key_bytes()),
                "signed_pre_keys": [{"id": 1}],
            },
            "signature": "00",
            "consume_opk_id": 1,
        })
        .to_string();
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(poison))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn identity_sovereign_mismatch_rejects() {
        let app = test_router();
        let a = Identity::generate().unwrap();
        let b = Identity::generate().unwrap();
        let bundle = serde_json::json!({
            "identity_key": hex::encode(a.verifying_key_bytes()),
            "signed_pre_keys": [{"id": 1}],
        });
        let hash = bundle_hash_hex(&bundle).unwrap();
        // Sign as A but claim B's sovereign_id
        let msg = canonical_upload_message(b.public_id(), &hash, None);
        let body = serde_json::json!({
            "sovereign_id": b.public_id(),
            "bundle": bundle,
            "signature": hex::encode(a.sign(&msg)),
        })
        .to_string();
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}
