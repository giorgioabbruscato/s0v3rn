//! Message storage REST API with object-level authorization (TASK-080 / SC-CRIT-001).
//!
//! # Errors
//!
//! - Missing/invalid capability (when required or when envelope presented) → `401`
//! - Capability not bound to stored owner → `403` / `404` (no ciphertext leak)
//! - Missing/wrong `deletion_signature` → `401`
//!
//! # Security
//!
//! Swarm/message id knowledge is not an ACL. Store persists `owner_id` (`Sov_…`).
//! Retrieve returns only that owner's rows. Delete requires Ed25519
//! `deletion_signature` over `DELETE|{message_id}` by the owner key.
//! Lab `capability_auth.require=false` may omit envelopes for smoke (Accepted Risk).

use axum::extract::{Extension, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sovereign_crypto::{verifying_key_from_public_id, Identity};

use crate::abuse::{
    check_ciphertext_len, check_rate, clamp_ttl, peer_fingerprint, verify_store_pow,
};
use crate::access_log;
use crate::api::capability_auth::{
    header_str, unix_now, verify_capability, VerifiedCapability, HDR_CAPABILITY_ID, HDR_NONCE,
    HDR_SIGNATURE, HDR_TIMESTAMP,
};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/messages", post(store))
        .route("/api/v1/messages/by-swarm/{swarm_id}", get(retrieve))
        .route("/api/v1/messages/{message_id}", delete(delete_msg))
}

#[derive(Deserialize)]
pub struct StoreBody {
    message_id: String,
    swarm_id: String,
    ciphertext_hex: String,
    /// Owner `Sov_…` binding; must match capability caller when auth is present.
    #[serde(default)]
    owner_public_id: String,
    #[serde(default = "default_ttl")]
    ttl_secs: i64,
    /// PoW nonce (TASK-082); challenge binds message_id|swarm_id|ciphertext_hex.
    #[serde(default)]
    pow_nonce: u64,
    /// PoW difficulty (≥ server `abuse.pow_min_difficulty`).
    #[serde(default)]
    pow_difficulty: u32,
}

fn default_ttl() -> i64 {
    24 * 60 * 60
}

#[derive(Serialize)]
struct MsgOut {
    message_id: String,
    ciphertext_hex: String,
}

#[derive(Deserialize, Default)]
pub struct DeleteBody {
    /// Hex Ed25519 signature over [`deletion_message`].
    #[serde(default)]
    deletion_signature: String,
}

/// Canonical bytes for Phase-4-style deletion proof.
///
/// # Examples
///
/// ```
/// use server::api::messages::deletion_message;
/// assert_eq!(deletion_message("m1"), b"DELETE|m1");
/// ```
pub fn deletion_message(message_id: &str) -> Vec<u8> {
    format!("DELETE|{message_id}").into_bytes()
}

/// Verify deletion signature against the stored owner public id.
pub fn verify_deletion_signature(
    owner_public_id: &str,
    message_id: &str,
    signature_hex: &str,
) -> Result<(), StatusCode> {
    if signature_hex.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let vk = verifying_key_from_public_id(owner_public_id).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig_bytes = hex::decode(signature_hex).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let sig: [u8; 64] = sig_bytes
        .as_slice()
        .try_into()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    Identity::verify_with_verifying_key(&vk, &deletion_message(message_id), &sig)
        .map_err(|_| StatusCode::UNAUTHORIZED)
}

/// Resolve caller public id. `None` = lab unscoped (only when global require=false).
fn caller_from_extension_or_headers(
    state: &AppState,
    method: &str,
    path: &str,
    body: &[u8],
    headers: &HeaderMap,
    capability: Option<Extension<VerifiedCapability>>,
) -> Result<Option<String>, StatusCode> {
    if let Some(Extension(cap)) = capability {
        return Ok(Some(cap.public_id));
    }
    let capability_id = header_str(headers, &HDR_CAPABILITY_ID).unwrap_or("");
    if capability_id.is_empty() && !state.config.node.capability_auth.require {
        return Ok(None);
    }
    let timestamp = header_str(headers, &HDR_TIMESTAMP).unwrap_or("");
    let nonce = header_str(headers, &HDR_NONCE).unwrap_or("");
    let signature = header_str(headers, &HDR_SIGNATURE).unwrap_or("");
    let max_skew = state.config.node.capability_auth.max_skew_secs.max(1);
    let id = verify_capability(
        method,
        path,
        body,
        capability_id,
        timestamp,
        nonce,
        signature,
        unix_now(),
        max_skew,
        &state.nonce_cache,
    )?;
    Ok(Some(id))
}

async fn store(
    State(state): State<AppState>,
    capability: Option<Extension<VerifiedCapability>>,
    headers: HeaderMap,
    Json(body): Json<StoreBody>,
) -> Result<StatusCode, StatusCode> {
    let cap_id = capability.as_ref().map(|Extension(c)| c.public_id.as_str());
    let peer = peer_fingerprint(cap_id, "rest");
    check_rate(
        &state,
        "msg",
        &peer,
        state.config.abuse.message_rate_per_min,
    )?;
    let raw = serde_json::to_vec(&serde_json::json!({
        "message_id": body.message_id,
        "swarm_id": body.swarm_id,
        "ciphertext_hex": body.ciphertext_hex,
        "owner_public_id": body.owner_public_id,
        "ttl_secs": body.ttl_secs,
        "pow_nonce": body.pow_nonce,
        "pow_difficulty": body.pow_difficulty,
    }))
    .map_err(|_| StatusCode::BAD_REQUEST)?;
    let caller = caller_from_extension_or_headers(
        &state,
        "POST",
        "/api/v1/messages",
        &raw,
        &headers,
        capability,
    )?;
    let owner = match caller {
        Some(id) => {
            if !body.owner_public_id.is_empty() && body.owner_public_id != id {
                access_log::audit("/api/v1/messages", "authz_fail", &peer);
                return Err(StatusCode::UNAUTHORIZED);
            }
            verifying_key_from_public_id(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
            id
        }
        None => String::new(),
    };
    let ttl = clamp_ttl(body.ttl_secs, &state.config.abuse)?;
    let ct = hex::decode(&body.ciphertext_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    check_ciphertext_len(ct.len(), &state.config.abuse)?;
    verify_store_pow(
        &body.message_id,
        &body.swarm_id,
        &body.ciphertext_hex,
        body.pow_nonce,
        body.pow_difficulty,
        &state.config.abuse,
    )?;
    state
        .db
        .store_message(&body.message_id, &body.swarm_id, &ct, ttl, &owner)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    access_log::audit("/api/v1/messages", "ok", &peer);
    Ok(StatusCode::CREATED)
}

async fn retrieve(
    State(state): State<AppState>,
    Path(swarm_id): Path<String>,
    capability: Option<Extension<VerifiedCapability>>,
    headers: HeaderMap,
) -> Result<Json<Vec<MsgOut>>, StatusCode> {
    let path = format!("/api/v1/messages/by-swarm/{swarm_id}");
    let caller =
        caller_from_extension_or_headers(&state, "GET", &path, b"", &headers, capability)?;
    let rows = match caller {
        Some(id) => {
            let rows = state
                .db
                .get_messages_for_owner(&swarm_id, &id, 100)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            if rows.is_empty() {
                return Err(StatusCode::NOT_FOUND);
            }
            rows
        }
        None => state
            .db
            .get_messages(&swarm_id, 100)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    };
    let out = rows
        .into_iter()
        .map(|(id, ct)| MsgOut {
            message_id: id,
            ciphertext_hex: hex::encode(ct),
        })
        .collect();
    Ok(Json(out))
}

async fn delete_msg(
    State(state): State<AppState>,
    Path(message_id): Path<String>,
    capability: Option<Extension<VerifiedCapability>>,
    headers: HeaderMap,
    body: Option<Json<DeleteBody>>,
) -> Result<StatusCode, StatusCode> {
    let path = format!("/api/v1/messages/{message_id}");
    let del_sig = body
        .as_ref()
        .map(|Json(b)| b.deletion_signature.clone())
        .unwrap_or_default();
    let raw = serde_json::to_vec(&serde_json::json!({
        "deletion_signature": del_sig,
    }))
    .map_err(|_| StatusCode::BAD_REQUEST)?;
    let caller =
        caller_from_extension_or_headers(&state, "DELETE", &path, &raw, &headers, capability)?;
    let (_swarm, owner) = state
        .db
        .message_meta(&message_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;

    match caller {
        Some(id) => {
            if owner.is_empty() || owner != id {
                return Err(StatusCode::FORBIDDEN);
            }
            verify_deletion_signature(&owner, &message_id, &del_sig)?;
        }
        None => {
            if !owner.is_empty() {
                return Err(StatusCode::UNAUTHORIZED);
            }
        }
    }

    state
        .db
        .delete_message(&message_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use crate::api::capability_auth::{
        sign_capability, unix_now, HDR_CAPABILITY_ID, HDR_NONCE, HDR_SIGNATURE, HDR_TIMESTAMP,
    };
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
        let key = [13u8; 32];
        let db = Db::open_memory(key).expect("db");
        let config = Config {
            node: NodeConfig {
                id: "msg-bola".into(),
                bind_address: "127.0.0.1:0".into(),
                grpc_address: "127.0.0.1:0".into(),
                data_dir: PathBuf::from("/tmp"),
                db_key_hex: hex::encode(key),
                lab: true,
                capability_auth: CapabilityAuthConfig {
                    require: true,
                    max_skew_secs: 300,
                },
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

    fn signed(
        identity: &Identity,
        method: &str,
        path: &str,
        body: &str,
        nonce: &str,
    ) -> Request<Body> {
        let ts = unix_now().to_string();
        let sig = sign_capability(identity, method, path, body.as_bytes(), &ts, nonce);
        Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .header(HDR_CAPABILITY_ID.as_str(), identity.public_id())
            .header(HDR_TIMESTAMP.as_str(), &ts)
            .header(HDR_NONCE.as_str(), nonce)
            .header(HDR_SIGNATURE.as_str(), sig)
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[test]
    fn deletion_canonical_stable() {
        assert_eq!(deletion_message("m1"), b"DELETE|m1");
    }

    #[tokio::test]
    async fn bola_matrix_a_vs_b() {
        use crate::abuse::solve_store_pow;

        let app = test_router();
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let ct_hex = hex::encode(b"secret-ct");
        let diff = 100u32;
        let pow_nonce = solve_store_pow("m-alice", "swarm-shared", &ct_hex, diff).unwrap();
        let store = serde_json::json!({
            "message_id": "m-alice",
            "swarm_id": "swarm-shared",
            "ciphertext_hex": ct_hex,
            "owner_public_id": alice.public_id(),
            "ttl_secs": 120,
            "pow_nonce": pow_nonce,
            "pow_difficulty": diff,
        })
        .to_string();
        let res = app
            .clone()
            .oneshot(signed(
                &alice,
                "POST",
                "/api/v1/messages",
                &store,
                "n-store-a",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let res = app
            .clone()
            .oneshot(signed(
                &bob,
                "GET",
                "/api/v1/messages/by-swarm/swarm-shared",
                "",
                "n-get-b",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);

        let res = app
            .clone()
            .oneshot(signed(
                &alice,
                "GET",
                "/api/v1/messages/by-swarm/swarm-shared",
                "",
                "n-get-a",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 1);

        let bob_del_sig = hex::encode(bob.sign(&deletion_message("m-alice")));
        let del_body = serde_json::json!({ "deletion_signature": bob_del_sig }).to_string();
        let res = app
            .clone()
            .oneshot(signed(
                &bob,
                "DELETE",
                "/api/v1/messages/m-alice",
                &del_body,
                "n-del-b",
            ))
            .await
            .unwrap();
        assert!(
            res.status() == StatusCode::FORBIDDEN || res.status() == StatusCode::UNAUTHORIZED,
            "got {}",
            res.status()
        );

        let alice_del_sig = hex::encode(alice.sign(&deletion_message("m-alice")));
        let del_body = serde_json::json!({ "deletion_signature": alice_del_sig }).to_string();
        let res = app
            .oneshot(signed(
                &alice,
                "DELETE",
                "/api/v1/messages/m-alice",
                &del_body,
                "n-del-a",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
    }
}
