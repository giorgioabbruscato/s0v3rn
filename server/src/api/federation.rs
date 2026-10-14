//! Tier-2 federation REST endpoints (FEAT-043 / FEAT-050 / TASK-085).
//!
//! Handshake requires allow-listed peers with Ed25519 signed challenges.
//! Lookup never claims home for unknown sovereign ids (404).
//! Handlers never log ciphertext, recovery material, or sovereign IDs at info level.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::debug;

use crate::abuse::{check_ciphertext_len, check_rate, peer_fingerprint};
use crate::access_log;
use crate::federation_auth::{
    accept_fresh, handshake_ack_message, handshake_req_message, local_identity, lookup_message,
    relay_ack_message, sign_hex, unix_now, verify_enrolled,
};
use crate::federation_client::FederationClient;
use crate::state::AppState;

/// Federation REST routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/federation/v1/handshake", post(handshake))
        .route("/federation/v1/message/relay", post(relay))
        .route("/federation/v1/user/lookup", get(lookup))
}

#[derive(Deserialize)]
pub struct HandshakeBody {
    peer_server: String,
    /// DPA acknowledgement flag (GDPR) — necessary but not sufficient (TASK-085).
    dpa_accepted: bool,
    /// Unix seconds (signed challenge).
    #[serde(default)]
    timestamp: String,
    /// Unique nonce hex.
    #[serde(default)]
    nonce: String,
    /// Hex Ed25519 signature over canonical handshake message.
    #[serde(default)]
    signature: String,
}

#[derive(Serialize)]
struct HandshakeOut {
    ok: bool,
    reputation: f64,
    peer_server: String,
    timestamp: String,
    nonce: String,
    signature: String,
}

async fn handshake(
    State(state): State<AppState>,
    Json(body): Json<HandshakeBody>,
) -> Result<Json<HandshakeOut>, StatusCode> {
    if !state.config.federation.enabled {
        return Err(StatusCode::NOT_FOUND);
    }
    if !body.dpa_accepted || body.peer_server.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    // TASK-085: allow-list + signed challenge (no honor-system admits).
    if !state.config.federation.is_enrolled(&body.peer_server) {
        debug!(target: "sovereign_node::federation", "handshake rejected: not enrolled");
        return Err(StatusCode::FORBIDDEN);
    }
    if !accept_fresh(
        &body.timestamp,
        &body.nonce,
        &state.nonce_cache,
        &format!("hs:{}", body.peer_server),
    ) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let msg = handshake_req_message(
        &body.peer_server,
        &body.timestamp,
        &body.nonce,
        body.dpa_accepted,
    );
    if !verify_enrolled(
        &state.config.federation,
        &body.peer_server,
        &msg,
        &body.signature,
    ) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Server-side reputation after auth (do not trust client-supplied scores).
    let reputation = 1.0_f64;
    state
        .db
        .put_node_status(&body.peer_server, reputation, true)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let identity = local_identity(&state.config.federation).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let ts = unix_now().to_string();
    let nonce = hex::encode({
        use rand::RngCore;
        let mut n = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut n);
        n
    });
    let ack = handshake_ack_message(
        &state.config.node.id,
        true,
        reputation,
        &ts,
        &nonce,
    );
    let signature = sign_hex(&identity, &ack);
    debug!(target: "sovereign_node::federation", "inbound handshake accepted");
    access_log::audit(
        "/federation/v1/handshake",
        "ok",
        &peer_fingerprint(None, &body.peer_server),
    );
    Ok(Json(HandshakeOut {
        ok: true,
        reputation,
        peer_server: state.config.node.id.clone(),
        timestamp: ts,
        nonce,
        signature,
    }))
}

#[derive(Deserialize)]
pub struct RelayBody {
    home_server: String,
    ciphertext_hex: String,
}

#[derive(Serialize)]
struct RelayOut {
    relayed: bool,
    message_id: String,
    peer_server: String,
    timestamp: String,
    nonce: String,
    signature: String,
}

async fn relay(
    State(state): State<AppState>,
    Json(body): Json<RelayBody>,
) -> Result<Json<RelayOut>, StatusCode> {
    if !state.config.federation.enabled {
        return Err(StatusCode::NOT_FOUND);
    }
    let peer = peer_fingerprint(None, &body.home_server);
    check_rate(
        &state,
        "fed",
        &peer,
        state.config.abuse.federation_rate_per_min,
    )?;
    let ct = hex::decode(&body.ciphertext_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    if ct.is_empty() || body.home_server.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    // Relay only from enrolled peers or self.
    if body.home_server != state.config.node.id
        && !state.config.federation.is_enrolled(&body.home_server)
    {
        return Err(StatusCode::FORBIDDEN);
    }
    check_ciphertext_len(ct.len(), &state.config.abuse)?;
    let mid = format!("fed-{}", hex::encode(&ct[..ct.len().min(8)]));
    debug!(
        target: "sovereign_node::federation",
        bytes = ct.len(),
        "inbound relay stored"
    );
    state
        .db
        .store_message(
            &mid,
            &format!("fed:{}", body.home_server),
            &ct,
            3600,
            "federation-relay",
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let identity = local_identity(&state.config.federation).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let ts = unix_now().to_string();
    let nonce = hex::encode({
        use rand::RngCore;
        let mut n = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut n);
        n
    });
    let ack = relay_ack_message(&state.config.node.id, true, &mid, &ts, &nonce);
    let signature = sign_hex(&identity, &ack);
    access_log::audit("/federation/v1/message/relay", "ok", &peer);
    Ok(Json(RelayOut {
        relayed: true,
        message_id: mid,
        peer_server: state.config.node.id.clone(),
        timestamp: ts,
        nonce,
        signature,
    }))
}

#[derive(Deserialize)]
pub struct LookupQuery {
    sovereign_id: String,
}

#[derive(Serialize)]
struct LookupOut {
    sovereign_id: String,
    home_server: String,
    timestamp: String,
    nonce: String,
    signature: String,
}

fn signed_lookup(state: &AppState, sovereign_id: &str, home_server: &str) -> Result<LookupOut, StatusCode> {
    let identity = local_identity(&state.config.federation).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let ts = unix_now().to_string();
    let nonce = hex::encode({
        use rand::RngCore;
        let mut n = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut n);
        n
    });
    let msg = lookup_message(sovereign_id, home_server, &ts, &nonce);
    let signature = sign_hex(&identity, &msg);
    Ok(LookupOut {
        sovereign_id: sovereign_id.to_string(),
        home_server: home_server.to_string(),
        timestamp: ts,
        nonce,
        signature,
    })
}

async fn lookup(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<LookupQuery>,
) -> Result<Json<Value>, StatusCode> {
    if !state.config.federation.enabled {
        return Err(StatusCode::NOT_FOUND);
    }
    if q.sovereign_id.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Local assignment wins — signed home claim.
    if state.db.get_swarm(&q.sovereign_id).is_ok() {
        debug!(target: "sovereign_node::federation", "lookup satisfied locally");
        let out = signed_lookup(&state, &q.sovereign_id, &state.config.node.id)?;
        return Ok(Json(json!(out)));
    }

    // Fan-out to configured peers (HTTP or HTTPS) with integrity checks.
    if !state.config.federation.peers.is_empty() {
        if let Ok(client) =
            FederationClient::from_config(&state.config.federation, &state.config.node.id)
        {
            for peer in &state.config.federation.peers {
                match client.lookup(peer, &q.sovereign_id).await {
                    Ok(reply) if !reply.home_server.is_empty() => {
                        debug!(target: "sovereign_node::federation", "lookup satisfied via peer");
                        // Re-sign as local attestation of verified peer claim, or pass through
                        // peer-signed fields (client already verified). Prefer pass-through.
                        return Ok(Json(json!({
                            "sovereign_id": reply.sovereign_id,
                            "home_server": reply.home_server,
                            "timestamp": reply.timestamp,
                            "nonce": reply.nonce,
                            "signature": reply.signature,
                        })));
                    }
                    Ok(_) => {}
                    Err(_) => {
                        debug!(target: "sovereign_node::federation", "lookup peer miss/unreachable");
                    }
                }
            }
        }
    }

    // TASK-085: unknown id → 404 (no default home claim / squatting).
    debug!(target: "sovereign_node::federation", "lookup unknown sovereign_id");
    Err(StatusCode::NOT_FOUND)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        AbuseConfig, CapabilityAuthConfig, Config, FederationConfig, GrpcTlsConfig, HttpConfig,
        IpfsConfig, NodeConfig, SwarmConfig,
    };
    use crate::db::Db;
    use crate::nonce_cache::NonceCache;
    use crate::push::PushDirectory;
    use axum::body::Body;
    use axum::http::Request;
    use sovereign_crypto::Identity;
    use std::collections::HashMap;
    use std::sync::Arc;
    use tower::ServiceExt;

    fn fed_app(peer_keys: HashMap<String, String>, signing_key_hex: String) -> axum::Router {
        let key = [55u8; 32];
        let config = Config {
            node: NodeConfig {
                id: "node-local".into(),
                bind_address: "127.0.0.1:0".into(),
                grpc_address: "127.0.0.1:0".into(),
                data_dir: std::path::PathBuf::from("/tmp"),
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
                enabled: true,
                peers: vec![],
                peer_keys,
                peer_node_ids: HashMap::new(),
                signing_key_hex,
            },
            ipfs: IpfsConfig::default(),
            abuse: AbuseConfig::default(),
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

    #[tokio::test]
    async fn random_peer_handshake_forbidden() {
        let seed = [9u8; 32];
        let app = fed_app(HashMap::new(), hex::encode(seed));
        let body = serde_json::json!({
            "peer_server": "attacker",
            "dpa_accepted": true,
            "timestamp": unix_now().to_string(),
            "nonce": "aa",
            "signature": "bb",
        });
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/federation/v1/handshake")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn enrolled_signed_handshake_ok_and_unknown_lookup_404() {
        let peer_seed = [11u8; 32];
        let local_seed = [12u8; 32];
        let peer_id = Identity::from_master_entropy(&peer_seed).unwrap();
        let mut keys = HashMap::new();
        keys.insert("node-peer".into(), hex::encode(peer_id.verifying_key_bytes()));
        let app = fed_app(keys, hex::encode(local_seed));

        let ts = unix_now().to_string();
        let nonce = "n-ok-1";
        let msg = handshake_req_message("node-peer", &ts, nonce, true);
        let sig = sign_hex(&peer_id, &msg);
        let body = serde_json::json!({
            "peer_server": "node-peer",
            "dpa_accepted": true,
            "timestamp": ts,
            "nonce": nonce,
            "signature": sig,
        });
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/federation/v1/handshake")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let res = app
            .oneshot(
                Request::builder()
                    .uri("/federation/v1/user/lookup?sovereign_id=Sov_never")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}
