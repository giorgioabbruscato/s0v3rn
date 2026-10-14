//! Shared application state wired in `main` (modular monolith boundary).

use std::sync::Arc;

use crate::config::Config;
use crate::db::Db;
use crate::nonce_cache::NonceCache;
use crate::push::PushDirectory;

/// Process-wide state for REST / gRPC handlers.
#[derive(Clone)]
pub struct AppState {
    /// Loaded configuration.
    pub config: Arc<Config>,
    /// Database.
    pub db: Db,
    /// Opaque device push registrations (FEAT-072).
    pub push: Arc<PushDirectory>,
    /// Capability nonce replay cache (TASK-078).
    pub nonce_cache: Arc<NonceCache>,
}
