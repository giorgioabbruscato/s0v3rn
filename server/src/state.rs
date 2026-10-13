//! Shared application state wired in `main` (modular monolith boundary).

use std::sync::Arc;

use crate::config::Config;
use crate::db::Db;

/// Process-wide state for REST / gRPC handlers.
#[derive(Clone)]
pub struct AppState {
    /// Loaded configuration.
    pub config: Arc<Config>,
    /// Database.
    pub db: Db,
}
