//! Swarm management REST API.

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::abuse::{check_rate, peer_fingerprint};
use crate::api::capability_auth::VerifiedCapability;
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/swarm/{sovereign_id}", get(get_swarm))
        .route("/api/v1/swarm/rotate", post(rotate))
}

#[derive(Serialize)]
struct SwarmOut {
    sovereign_id: String,
    nodes: Vec<String>,
    epoch: u64,
}

#[derive(Deserialize)]
pub struct RotateBody {
    sovereign_id: String,
    /// Candidate node ids for hash assignment.
    directory: Vec<String>,
}

async fn get_swarm(
    State(state): State<AppState>,
    Path(sovereign_id): Path<String>,
) -> Result<Json<SwarmOut>, StatusCode> {
    let peer = peer_fingerprint(Some(&sovereign_id), "swarm-get");
    check_rate(
        &state,
        "swarm_get",
        &peer,
        state.config.abuse.swarm_get_rate_per_min,
    )?;
    match state.db.get_swarm(&sovereign_id) {
        Ok((nodes_json, epoch)) => {
            let nodes: Vec<String> =
                serde_json::from_str(&nodes_json).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(Json(SwarmOut {
                sovereign_id,
                nodes,
                epoch,
            }))
        }
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn rotate(
    State(state): State<AppState>,
    capability: Option<Extension<VerifiedCapability>>,
    Json(body): Json<RotateBody>,
) -> Result<Json<SwarmOut>, StatusCode> {
    // When capability auth is on, caller must own the sovereign_id being rotated (SC-HIGH-001).
    if state.config.node.capability_auth.require {
        let Extension(cap) = capability.ok_or(StatusCode::UNAUTHORIZED)?;
        if cap.public_id != body.sovereign_id {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }
    if body.directory.len() < 7 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / (state.config.swarm.rotation_hours.max(1) * 3600))
        .unwrap_or(0);
    let nodes = assign_nodes(&body.sovereign_id, &body.directory, epoch);
    let nodes_json = serde_json::to_string(&nodes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    state
        .db
        .put_swarm(&body.sovereign_id, &nodes_json, epoch)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // Drop unavailable nodes by reputation when present.
    Ok(Json(SwarmOut {
        sovereign_id: body.sovereign_id,
        nodes,
        epoch,
    }))
}

fn assign_nodes(sovereign_id: &str, directory: &[String], epoch: u64) -> Vec<String> {
    let mut scored: Vec<(u64, String)> = directory
        .iter()
        .map(|id| {
            let mut h = Sha256::new();
            h.update(sovereign_id.as_bytes());
            h.update(epoch.to_be_bytes());
            h.update(id.as_bytes());
            let dig = h.finalize();
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&dig[..8]);
            (u64::from_be_bytes(arr), id.clone())
        })
        .collect();
    scored.sort_by_key(|(s, _)| *s);
    scored.into_iter().take(7).map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignment_deterministic() {
        let dir: Vec<_> = (0..10).map(|i| format!("n{i}")).collect();
        let a = assign_nodes("Sov_a", &dir, 1);
        let b = assign_nodes("Sov_a", &dir, 1);
        assert_eq!(a, b);
        assert_eq!(a.len(), 7);
    }
}
