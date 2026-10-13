//! Tier-2 federation REST endpoints.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::state::AppState;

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
    let ct = hex::decode(&body.ciphertext_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    // Store under a federation swarm id derived from home_server.
    let mid = format!("fed-{}", hex::encode(&ct[..ct.len().min(8)]));
    state
        .db
        .store_message(&mid, &format!("fed:{}", body.home_server), &ct, 3600)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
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
    // Local node is home unless swarm assignment says otherwise.
    let home = state
        .db
        .get_swarm(&q.sovereign_id)
        .ok()
        .map(|_| state.config.node.id.clone())
        .unwrap_or_else(|| state.config.node.id.clone());
    Ok(Json(json!({
        "sovereign_id": q.sovereign_id,
        "home_server": home,
    })))
}
