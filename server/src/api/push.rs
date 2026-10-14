//! Device push registration REST (FEAT-072 / ADR-003).

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::push::PushRegistration;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/devices/push", post(register))
}

#[derive(Deserialize)]
pub struct RegisterBody {
    device_id: String,
    push_token: String,
    #[serde(default = "default_provider")]
    provider: String,
    /// Optional owner `Sov_…` for DSAR unregister fan-out (TASK-105).
    #[serde(default)]
    owner_public_id: String,
}

fn default_provider() -> String {
    "mock".into()
}

#[derive(Serialize)]
struct RegisterOut {
    ok: bool,
}

async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterBody>,
) -> Result<Json<RegisterOut>, StatusCode> {
    // Never log push_token.
    state
        .push
        .register(PushRegistration {
            device_id: body.device_id,
            push_token: body.push_token,
            provider: body.provider,
            owner_id: body.owner_public_id,
        })
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok(Json(RegisterOut { ok: true }))
}
