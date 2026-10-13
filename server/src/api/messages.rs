//! Message storage REST API.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    // Axum cannot register two distinct `{param}` names on the same path template;
    // retrieve uses `/by-swarm/` to match Sprint 6 intent without route conflict.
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
    #[serde(default = "default_ttl")]
    ttl_secs: i64,
}

fn default_ttl() -> i64 {
    24 * 60 * 60
}

#[derive(Serialize)]
struct MsgOut {
    message_id: String,
    ciphertext_hex: String,
}

async fn store(
    State(state): State<AppState>,
    Json(body): Json<StoreBody>,
) -> Result<StatusCode, StatusCode> {
    let ct = hex::decode(&body.ciphertext_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    state
        .db
        .store_message(&body.message_id, &body.swarm_id, &ct, body.ttl_secs)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(StatusCode::CREATED)
}

async fn retrieve(
    State(state): State<AppState>,
    Path(swarm_id): Path<String>,
) -> Result<Json<Vec<MsgOut>>, StatusCode> {
    let rows = state
        .db
        .get_messages(&swarm_id, 100)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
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
) -> Result<StatusCode, StatusCode> {
    state
        .db
        .delete_message(&message_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(StatusCode::NO_CONTENT)
}
