//! Pre-key management REST API.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::Value;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/prekeys/{sovereign_id}", get(download))
        .route("/api/v1/prekeys/upload", post(upload))
}

#[derive(Deserialize)]
pub struct UploadBody {
    sovereign_id: String,
    /// PreKeyBundle JSON (client verifies SPK signatures).
    bundle: Value,
    /// Optional OPK id to mark consumed.
    consume_opk_id: Option<u32>,
}

async fn upload(
    State(state): State<AppState>,
    Json(body): Json<UploadBody>,
) -> Result<StatusCode, StatusCode> {
    rate(&state, &format!("up:{}", body.sovereign_id))?;
    let bytes = serde_json::to_vec(&body.bundle).map_err(|_| StatusCode::BAD_REQUEST)?;
    if body.bundle.get("identity_key").is_none() || body.bundle.get("signed_pre_keys").is_none() {
        return Err(StatusCode::BAD_REQUEST);
    }
    state
        .db
        .put_prekeys(&body.sovereign_id, &bytes)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if let Some(opk) = body.consume_opk_id {
        let _ = state.db.consume_opk(&body.sovereign_id, opk);
    }
    Ok(StatusCode::CREATED)
}

async fn download(
    State(state): State<AppState>,
    Path(sovereign_id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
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
