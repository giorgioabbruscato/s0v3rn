//! REST API routers (Axum). Handlers depend only on [`crate::state::AppState`].

#[cfg(test)]
mod abuse_tests;
pub mod capability_auth;
pub mod dsar;
mod federation;
mod health;
pub mod messages;
pub mod prekeys;
mod push;
mod recovery;
mod swarm;

use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::Router;

use crate::state::AppState;

use capability_auth::capability_middleware;

/// Build the full HTTP router.
///
/// `GET /health` stays unauthenticated. When `capability_auth.require` is true,
/// `/api/v1/*` and `/federation/v1/*` go through Ed25519 capability middleware (TASK-078).
/// Explicit [`DefaultBodyLimit`] enforces TASK-082 body caps.
pub fn router(state: AppState) -> Router {
    let body_limit = state.config.abuse.body_limit_bytes;
    let protected = Router::new()
        .merge(messages::router())
        .merge(prekeys::router())
        .merge(swarm::router())
        .merge(recovery::router())
        .merge(federation::router())
        .merge(push::router())
        .merge(dsar::router())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            capability_middleware,
        ));

    Router::new()
        .merge(health::router())
        .merge(protected)
        .layer(DefaultBodyLimit::max(body_limit))
        .with_state(state)
}
