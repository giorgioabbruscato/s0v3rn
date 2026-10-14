//! Recovery vault REST API (24h TTL, guardian-token auth — TASK-079).
//!
//! # Errors
//!
//! - Missing/wrong guardian token on retrieve → `401`
//! - Duplicate `vault_id` → `409` (original fragment retained)
//! - Expired / already retrieved → `404`
//!
//! # Security
//!
//! Guardian tokens are hashed (SHA-256) at create; never logged. Retrieve uses
//! constant-time compare. Weak client `vault_id` values are replaced with a
//! server-minted 128-bit hex id.
//!
//! # Examples
//!
//! Create with a ≥16-char `guardian_token`, then retrieve once with header
//! `X-Sovereign-Guardian-Token`. Replay returns `404`.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::abuse::{check_rate, peer_fingerprint};
use crate::access_log;
use crate::db::DbError;
use crate::state::AppState;

/// Header presenting the guardian secret on retrieve.
pub const HDR_GUARDIAN_TOKEN: &str = "x-sovereign-guardian-token";

/// Minimum accepted guardian token length (bytes of UTF-8).
const MIN_TOKEN_LEN: usize = 16;
/// Minimum accepted client-supplied vault id length (hex chars ≈ 128-bit).
const MIN_VAULT_ID_LEN: usize = 32;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/recovery/vault", post(create))
        .route("/api/v1/recovery/vault/{vault_id}", get(retrieve))
}

#[derive(Deserialize)]
pub struct CreateBody {
    /// Optional client id; short/empty values are replaced by a server mint.
    #[serde(default)]
    vault_id: String,
    fragment_hex: String,
    /// High-entropy guardian auth token (≥16 chars; hashed at rest).
    guardian_token: String,
}

#[derive(Serialize)]
struct CreateOut {
    vault_id: String,
    ttl_hours: u32,
}

/// Mint a 128-bit vault id (32 lowercase hex chars).
pub fn mint_vault_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn resolve_vault_id(requested: &str) -> String {
    if requested.len() >= MIN_VAULT_ID_LEN {
        requested.to_string()
    } else {
        mint_vault_id()
    }
}

async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<Json<CreateOut>, StatusCode> {
    let peer = peer_fingerprint(None, "recovery");
    check_rate(
        &state,
        "recovery",
        &peer,
        state.config.abuse.recovery_rate_per_min,
    )?;
    if body.guardian_token.len() < MIN_TOKEN_LEN {
        return Err(StatusCode::BAD_REQUEST);
    }
    let frag = hex::decode(&body.fragment_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    if frag.len() > state.config.abuse.ciphertext_max_bytes {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let vault_id = resolve_vault_id(&body.vault_id);
    match state
        .db
        .create_vault(&vault_id, &frag, &body.guardian_token)
    {
        Ok(()) => {
            access_log::audit("/api/v1/recovery/vault", "ok", &peer);
            Ok(Json(CreateOut {
                vault_id,
                ttl_hours: 24,
            }))
        }
        Err(DbError::Conflict) => Err(StatusCode::CONFLICT),
        Err(DbError::Invalid) => Err(StatusCode::BAD_REQUEST),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn retrieve(
    State(state): State<AppState>,
    Path(vault_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = headers
        .get(HDR_GUARDIAN_TOKEN)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if token.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    match state.db.take_vault(&vault_id, token) {
        Ok(frag) => Ok(Json(serde_json::json!({
            "vault_id": vault_id,
            "fragment_hex": hex::encode(frag),
        }))),
        Err(DbError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(DbError::NotFound) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mint_vault_id_is_128_bit_hex() {
        let id = mint_vault_id();
        assert_eq!(id.len(), MIN_VAULT_ID_LEN);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn resolve_keeps_strong_client_id() {
        let strong = "a".repeat(MIN_VAULT_ID_LEN);
        assert_eq!(resolve_vault_id(&strong), strong);
        let weak = resolve_vault_id("v1");
        assert_eq!(weak.len(), MIN_VAULT_ID_LEN);
        assert_ne!(weak, "v1");
    }
}
