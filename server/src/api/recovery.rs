//! Recovery vault REST API (24h TTL).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/recovery/vault", post(create))
        .route("/api/v1/recovery/vault/{vault_id}", get(retrieve))
}

#[derive(Deserialize)]
pub struct CreateBody {
    vault_id: String,
    fragment_hex: String,
    /// Guardian auth token (opaque; must be non-empty).
    guardian_token: String,
}

#[derive(Serialize)]
struct CreateOut {
    vault_id: String,
    ttl_hours: u32,
}

async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<Json<CreateOut>, StatusCode> {
    if body.guardian_token.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let frag = hex::decode(&body.fragment_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    state
        .db
        .create_vault(&body.vault_id, &frag)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(CreateOut {
        vault_id: body.vault_id,
        ttl_hours: 24,
    }))
}

async fn retrieve(
    State(state): State<AppState>,
    Path(vault_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let frag = state
        .db
        .take_vault(&vault_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(serde_json::json!({
        "vault_id": vault_id,
        "fragment_hex": hex::encode(frag),
    })))
}
