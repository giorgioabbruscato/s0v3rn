//! DSAR erase/export-by-proof (TASK-105 / SC-HIGH-007–009).
//!
//! # Errors
//!
//! - Missing/invalid capability → `401`
//! - Capability id ≠ requested `sovereign_id` → `403`
//! - Malformed body → `400`
//!
//! # Security
//!
//! Erase/export require proof-of-possession of the subject identity (capability
//! envelope). Responses never invent a PII registry; erase receipts include
//! only a SHA-256 subject hash + row counts. Full Art. 15/20 portability of
//! mnemonic/sealed identity remains **client-side** (see DSAR runbook).
//!
//! # Examples
//!
//! `POST /api/v1/dsar/erase` with capability matching `sovereign_id`.
//! `GET /api/v1/dsar/export` returns node-held opaque rows for the caller.

use axum::extract::{Extension, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::api::capability_auth::{
    header_str, unix_now, verify_capability, VerifiedCapability, HDR_CAPABILITY_ID, HDR_NONCE,
    HDR_SIGNATURE, HDR_TIMESTAMP,
};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/dsar/erase", post(erase))
        .route("/api/v1/dsar/export", get(export))
}

#[derive(Deserialize)]
pub struct EraseBody {
    /// Subject `Sov_…` — must match verified capability id.
    sovereign_id: String,
}

#[derive(Serialize)]
struct EraseOut {
    /// SHA-256 hex of `sovereign_id` (receipt; not a registry).
    subject_hash: String,
    messages_removed: u64,
    prekeys_removed: u64,
    used_opks_removed: u64,
    swarm_removed: u64,
    push_devices_removed: u64,
}

#[derive(Serialize)]
struct ExportOut {
    sovereign_id: String,
    /// Scope note for operators / clients.
    scope: &'static str,
    prekeys_bundle_hex: Option<String>,
    swarm: Option<SwarmOut>,
    messages: Vec<MsgOut>,
    used_opk_ids: Vec<u32>,
}

#[derive(Serialize)]
struct SwarmOut {
    nodes_json: String,
    epoch: u64,
}

#[derive(Serialize)]
struct MsgOut {
    message_id: String,
    swarm_id: String,
    ciphertext_hex: String,
    expires_at: i64,
}

/// SHA-256 hex of subject id for erasure receipts (no plaintext id retained).
pub fn subject_hash_hex(sovereign_id: &str) -> String {
    hex::encode(Sha256::digest(sovereign_id.as_bytes()))
}

fn require_caller(
    state: &AppState,
    method: &str,
    path: &str,
    body: &[u8],
    headers: &HeaderMap,
    capability: Option<Extension<VerifiedCapability>>,
) -> Result<String, StatusCode> {
    if let Some(Extension(cap)) = capability {
        return Ok(cap.public_id);
    }
    let capability_id = header_str(headers, &HDR_CAPABILITY_ID).unwrap_or("");
    let timestamp = header_str(headers, &HDR_TIMESTAMP).unwrap_or("");
    let nonce = header_str(headers, &HDR_NONCE).unwrap_or("");
    let signature = header_str(headers, &HDR_SIGNATURE).unwrap_or("");
    let max_skew = state.config.node.capability_auth.max_skew_secs.max(1);
    verify_capability(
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
    )
}

async fn erase(
    State(state): State<AppState>,
    capability: Option<Extension<VerifiedCapability>>,
    headers: HeaderMap,
    Json(body): Json<EraseBody>,
) -> Result<Json<EraseOut>, StatusCode> {
    let raw = serde_json::to_vec(&serde_json::json!({
        "sovereign_id": body.sovereign_id,
    }))
    .map_err(|_| StatusCode::BAD_REQUEST)?;
    let caller = require_caller(
        &state,
        "POST",
        "/api/v1/dsar/erase",
        &raw,
        &headers,
        capability,
    )?;
    if caller != body.sovereign_id {
        return Err(StatusCode::FORBIDDEN);
    }
    let counts = state
        .db
        .erase_subject(&body.sovereign_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let push_n = state
        .push
        .unregister_owner(&body.sovereign_id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(EraseOut {
        subject_hash: subject_hash_hex(&body.sovereign_id),
        messages_removed: counts.messages,
        prekeys_removed: counts.prekeys,
        used_opks_removed: counts.used_opks,
        swarm_removed: counts.swarm,
        push_devices_removed: push_n,
    }))
}

async fn export(
    State(state): State<AppState>,
    capability: Option<Extension<VerifiedCapability>>,
    headers: HeaderMap,
) -> Result<Json<ExportOut>, StatusCode> {
    let caller = require_caller(
        &state,
        "GET",
        "/api/v1/dsar/export",
        b"",
        &headers,
        capability,
    )?;
    let exp = state
        .db
        .export_subject(&caller)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(ExportOut {
        sovereign_id: exp.sovereign_id,
        scope: "node-held-opaque-only; full Art.15/20 portability is client mnemonic/sealed backup — see _config/privacy/dsar-operator-runbook.md; counsel #8 open",
        prekeys_bundle_hex: exp.prekeys_bundle_hex,
        swarm: exp.swarm.map(|s| SwarmOut {
            nodes_json: s.nodes_json,
            epoch: s.epoch,
        }),
        messages: exp
            .messages
            .into_iter()
            .map(|m| MsgOut {
                message_id: m.message_id,
                swarm_id: m.swarm_id,
                ciphertext_hex: m.ciphertext_hex,
                expires_at: m.expires_at,
            })
            .collect(),
        used_opk_ids: exp.used_opk_ids,
    }))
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
    use crate::push::{PushDirectory, PushRegistration};
    use sovereign_crypto::Identity;
    use std::path::PathBuf;
    use std::sync::Arc;

    fn test_app() -> (axum::Router, AppState) {
        let key = [21u8; 32];
        let db = Db::open_memory(key).expect("db");
        let config = Config {
            node: NodeConfig {
                id: "dsar-test".into(),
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
        (crate::api::router(state.clone()), state)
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
        let mut b = Request::builder()
            .method(method)
            .uri(path)
            .header(HDR_CAPABILITY_ID.as_str(), identity.public_id())
            .header(HDR_TIMESTAMP.as_str(), &ts)
            .header(HDR_NONCE.as_str(), nonce)
            .header(HDR_SIGNATURE.as_str(), sig);
        if method != "GET" {
            b = b.header("content-type", "application/json");
        }
        b.body(Body::from(body.to_string())).unwrap()
    }

    #[test]
    fn subject_hash_stable() {
        assert_eq!(
            subject_hash_hex("Sov_x").len(),
            64,
            "sha256 hex length"
        );
    }

    #[tokio::test]
    async fn erase_a_does_not_remove_b() {
        let (app, state) = test_app();
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();

        state
            .db
            .store_message("m-a", "swarm", b"ct-a", 120, alice.public_id())
            .unwrap();
        state
            .db
            .store_message("m-b", "swarm", b"ct-b", 120, bob.public_id())
            .unwrap();
        state
            .db
            .put_prekeys(alice.public_id(), br#"{"identity_key":"aa"}"#)
            .unwrap();
        state
            .db
            .put_prekeys(bob.public_id(), br#"{"identity_key":"bb"}"#)
            .unwrap();
        state
            .db
            .put_swarm(alice.public_id(), r#"["n1"]"#, 1)
            .unwrap();
        state.db.consume_opk(alice.public_id(), 1).unwrap();
        state
            .push
            .register(
                PushRegistration {
                    device_id: "dev-a".into(),
                    push_token: "tok-a".into(),
                    provider: "mock".into(),
                    owner_id: alice.public_id().to_string(),
                    registered_at: 0,
                },
                100,
                3600,
            )
            .unwrap();
        state
            .push
            .register(
                PushRegistration {
                    device_id: "dev-b".into(),
                    push_token: "tok-b".into(),
                    provider: "mock".into(),
                    owner_id: bob.public_id().to_string(),
                    registered_at: 0,
                },
                100,
                3600,
            )
            .unwrap();

        let erase = serde_json::json!({ "sovereign_id": alice.public_id() }).to_string();
        let res = app
            .clone()
            .oneshot(signed(
                &alice,
                "POST",
                "/api/v1/dsar/erase",
                &erase,
                "n-erase-a",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["messages_removed"], 1);
        assert_eq!(v["prekeys_removed"], 1);
        assert_eq!(v["swarm_removed"], 1);
        assert_eq!(v["used_opks_removed"], 1);
        assert_eq!(v["push_devices_removed"], 1);
        assert_eq!(v["subject_hash"], subject_hash_hex(alice.public_id()));

        assert!(state.db.get_prekeys(alice.public_id()).is_err());
        assert!(state.db.get_prekeys(bob.public_id()).is_ok());
        assert!(state
            .db
            .get_messages_for_owner("swarm", bob.public_id(), 10)
            .unwrap()
            .len()
            == 1);
        assert!(state.push.owner_registered(bob.public_id()));
        assert!(!state.push.owner_registered(alice.public_id()));
    }

    #[tokio::test]
    async fn export_returns_only_caller_rows() {
        let (app, state) = test_app();
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        state
            .db
            .store_message("m-a", "s", b"a", 120, alice.public_id())
            .unwrap();
        state
            .db
            .store_message("m-b", "s", b"b", 120, bob.public_id())
            .unwrap();
        state
            .db
            .put_prekeys(alice.public_id(), br#"{"k":1}"#)
            .unwrap();

        let res = app
            .oneshot(signed(
                &alice,
                "GET",
                "/api/v1/dsar/export",
                "",
                "n-export-a",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["sovereign_id"], alice.public_id());
        assert_eq!(v["messages"].as_array().unwrap().len(), 1);
        assert_eq!(v["messages"][0]["message_id"], "m-a");
        assert!(v["prekeys_bundle_hex"].as_str().is_some());
        assert!(v["scope"].as_str().unwrap().contains("client mnemonic"));
    }

    #[tokio::test]
    async fn erase_foreign_capability_forbidden() {
        let (app, _) = test_app();
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let erase = serde_json::json!({ "sovereign_id": alice.public_id() }).to_string();
        let res = app
            .oneshot(signed(
                &bob,
                "POST",
                "/api/v1/dsar/erase",
                &erase,
                "n-erase-x",
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }
}
