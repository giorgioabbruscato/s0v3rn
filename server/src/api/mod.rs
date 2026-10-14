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
#[cfg(test)]
mod secure_defaults_tests;
mod swarm;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::middleware;
use axum::Router;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::state::AppState;

use capability_auth::{
    capability_middleware, HDR_CAPABILITY_ID, HDR_NONCE, HDR_SIGNATURE, HDR_TIMESTAMP,
};

/// Build CORS layer from an explicit allow-list (TASK-084).
///
/// Empty list → no `Access-Control-Allow-Origin` (browsers blocked). Never mirrors
/// arbitrary `Origin` / never uses credentialed wildcard.
fn cors_layer(origins: &[String]) -> CorsLayer {
    if origins.is_empty() {
        return CorsLayer::new();
    }
    let list: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o.trim()).ok())
        .collect();
    if list.is_empty() {
        return CorsLayer::new();
    }
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(list))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            HDR_CAPABILITY_ID.clone(),
            HDR_TIMESTAMP.clone(),
            HDR_NONCE.clone(),
            HDR_SIGNATURE.clone(),
            HeaderName::from_static("x-sovereign-guardian-token"),
        ])
}

/// Build the full HTTP router.
///
/// `GET /health` stays unauthenticated and status-only. When `capability_auth.require`
/// is true, `/api/v1/*` and `/federation/v1/*` go through Ed25519 capability middleware
/// (TASK-078). Explicit [`DefaultBodyLimit`], CORS allow-list, and baseline security
/// headers enforce TASK-082 / TASK-084.
///
/// # Security
///
/// - Body over `abuse.body_limit_bytes` → `413`
/// - Unknown `Origin` never reflected in `Access-Control-Allow-Origin`
/// - Headers: `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Cache-Control`
pub fn router(state: AppState) -> Router {
    let body_limit = state.config.abuse.body_limit_bytes;
    let cors = cors_layer(&state.config.http.cors_origins);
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
        .layer(cors)
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .with_state(state)
}
