//! Capability nonce replay cache (TASK-078).

use std::collections::HashMap;
use std::sync::Mutex;

/// In-memory nonce replay cache (identity|nonce → expiry unix secs).
#[derive(Debug, Default)]
pub struct NonceCache {
    inner: Mutex<HashMap<String, u64>>,
}

impl NonceCache {
    /// Record a nonce; returns `false` if already seen and not expired.
    pub fn try_use(&self, identity: &str, nonce: &str, now: u64, ttl_secs: u64) -> bool {
        let key = format!("{identity}|{nonce}");
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.retain(|_, exp| *exp > now);
        if let Some(exp) = guard.get(&key) {
            if *exp > now {
                return false;
            }
        }
        guard.insert(key, now.saturating_add(ttl_secs));
        true
    }
}
