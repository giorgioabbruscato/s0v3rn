//! REST API routers (Axum). Handlers depend only on [`crate::state::AppState`].

mod federation;
mod health;
mod messages;
mod prekeys;
mod push;
mod recovery;
mod swarm;

use axum::Router;

use crate::state::AppState;

/// Build the full HTTP router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(health::router())
        .merge(messages::router())
        .merge(prekeys::router())
        .merge(swarm::router())
        .merge(recovery::router())
        .merge(federation::router())
        .merge(push::router())
        .with_state(state)
}
