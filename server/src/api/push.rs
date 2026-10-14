//! Device push registration REST (FEAT-072 / ADR-003) + TASK-082 caps.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::abuse::{check_rate, peer_fingerprint};
use crate::access_log;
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
    let peer = peer_fingerprint(None, &body.device_id);
    check_rate(
        &state,
        "push",
        &peer,
        state.config.abuse.push_rate_per_min,
    )?;
    // Never log push_token.
    match state.push.register(
        PushRegistration {
            device_id: body.device_id,
            push_token: body.push_token,
            provider: body.provider,
            owner_id: body.owner_public_id,
            registered_at: 0,
        },
        state.config.abuse.push_max_entries,
        state.config.abuse.push_ttl_secs,
    ) {
        Ok(()) => {
            access_log::audit("/api/v1/devices/push", "ok", &peer);
            Ok(Json(RegisterOut { ok: true }))
        }
        Err(e) if e == "PUSH_CAPACITY" => {
            access_log::audit("/api/v1/devices/push", "capacity", &peer);
            Err(StatusCode::INSUFFICIENT_STORAGE)
        }
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}
