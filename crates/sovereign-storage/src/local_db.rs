//! Phase 5 client local DB policy (ADR-002 / FEAT-047).
//!
//! Server SQLCipher integration lives in `server::db`. Clients must follow the
//! same **key-at-open** encrypted SQLite model; this module documents the
//! contract without linking SQLCipher into `sovereign-crypto` or this crate.

/// Requirements for a client-local encrypted SQLite file.
#[derive(Debug, Clone, Copy)]
pub struct ClientLocalDbPolicy {
    /// Relative filename under the app sandbox.
    pub filename: &'static str,
    /// Whether SQLCipher-compatible encryption at rest is mandatory.
    pub require_sqlcipher: bool,
}

/// Default policy for Flutter/desktop local DB wiring.
///
/// # Examples
///
/// ```
/// use sovereign_storage::local_db::client_local_db_policy;
/// let p = client_local_db_policy();
/// assert!(p.require_sqlcipher);
/// assert_eq!(p.filename, "local.db");
/// ```
///
/// # Security
///
/// Supply the DB key from OS keystore/secure storage — never hardcode or log it.
/// No plaintext production fallback.
pub fn client_local_db_policy() -> ClientLocalDbPolicy {
    ClientLocalDbPolicy {
        filename: "local.db",
        require_sqlcipher: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_requires_sqlcipher() {
        let p = client_local_db_policy();
        assert!(p.require_sqlcipher);
        assert_eq!(p.filename, "local.db");
    }
}
