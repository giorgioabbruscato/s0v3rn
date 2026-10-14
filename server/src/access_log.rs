//! Structured access audit logs (TASK-082 / Hunt G-01).
//!
//! Fields: route, outcome, peer fingerprint. **Never** bodies, tokens,
//! ciphertext, DB keys, or guardian secrets.

use sha2::{Digest, Sha256};

/// Emit a single access audit line (info).
pub fn audit(route: &str, outcome: &str, peer: &str) {
    let peer_fp = fingerprint(peer);
    tracing::info!(
        target: "sovereign_node::access",
        route,
        outcome,
        peer = %peer_fp,
        "access"
    );
}

/// Short hex fingerprint of a peer/capability hint (not reversible to raw IP).
pub fn fingerprint(peer: &str) -> String {
    if peer.is_empty() || peer == "n/a" {
        return "n/a".into();
    }
    let dig = Sha256::digest(peer.as_bytes());
    hex::encode(&dig[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_stable_and_short() {
        let a = fingerprint("cap:Sov_abc");
        let b = fingerprint("cap:Sov_abc");
        assert_eq!(a, b);
        assert_eq!(a.len(), 16);
        assert!(!a.contains("Sov_"));
    }

    #[test]
    fn audit_does_not_panic() {
        audit("/api/v1/messages", "ok", "peer-1");
        audit("/api/v1/messages", "rate_limited", "token-should-not-appear-raw");
    }
}
