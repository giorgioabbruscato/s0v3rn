//! Tier-2 federation REST endpoints (FEAT-043) + live peer fan-out (FEAT-050).
//!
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
    /// DPA acknowledgement flag (GDPR).
    dpa_accepted: bool,
}

#[derive(Serialize)]
struct HandshakeOut {
    ok: bool,
    reputation: f64,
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
    debug!(target: "sovereign_node::federation", "inbound handshake accepted");
    state
        .db
        .put_node_status(&body.peer_server, 1.0, true)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(HandshakeOut {
        ok: true,
        reputation: 1.0,
    }))
}

#[derive(Deserialize)]
pub struct RelayBody {
    home_server: String,
    ciphertext_hex: String,
}

async fn relay(
    State(state): State<AppState>,
    Json(body): Json<RelayBody>,
) -> Result<Json<Value>, StatusCode> {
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
    check_ciphertext_len(ct.len(), &state.config.abuse)?;
    // Store under a federation swarm id derived from home_server.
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
    access_log::audit("/federation/v1/message/relay", "ok", &peer);
    Ok(Json(json!({ "relayed": true, "message_id": mid })))
}

#[derive(Deserialize)]
pub struct LookupQuery {
    sovereign_id: String,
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

    // Local assignment wins.
    if state.db.get_swarm(&q.sovereign_id).is_ok() {
        debug!(target: "sovereign_node::federation", "lookup satisfied locally");
        return Ok(Json(json!({
            "sovereign_id": q.sovereign_id,
            "home_server": state.config.node.id,
        })));
    }

    // Fan-out to configured peers (HTTP or HTTPS).
    if !state.config.federation.peers.is_empty() {
        if let Ok(client) = FederationClient::new() {
            for peer in &state.config.federation.peers {
                match client.lookup(peer, &q.sovereign_id).await {
                    Ok(reply) if !reply.home_server.is_empty() => {
                        debug!(target: "sovereign_node::federation", "lookup satisfied via peer");
                        return Ok(Json(json!({
                            "sovereign_id": q.sovereign_id,
                            "home_server": reply.home_server,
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

    // Default: this node claims home (no PII beyond the public id in the response body).
    debug!(target: "sovereign_node::federation", "lookup defaulting to local home");
    Ok(Json(json!({
        "sovereign_id": q.sovereign_id,
        "home_server": state.config.node.id,
    })))
}
