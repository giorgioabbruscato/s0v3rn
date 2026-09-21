//! Local recovery vault with TTL for collecting opened Shamir shares.

use std::time::{Duration, Instant};

use crate::shamir::RecoveryShare;
use crate::Identity;
use crate::CryptoError;

/// Default async recovery window (24 hours).
pub const DEFAULT_VAULT_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Collects opened recovery shares until threshold or TTL expiry.
///
/// # Security
///
/// Shares held in memory are secret. Call [`RecoveryVault::clear`] after use.
#[derive(Debug)]
pub struct RecoveryVault {
    threshold: u8,
    expires_at: Instant,
    shares: Vec<RecoveryShare>,
}

impl RecoveryVault {
    /// Create a vault with threshold `k` and the given TTL.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    /// use sovereign_crypto::RecoveryVault;
    ///
    /// let vault = RecoveryVault::new(3, Duration::from_secs(60));
    /// assert!(!vault.is_expired());
    /// ```
    pub fn new(threshold: u8, ttl: Duration) -> Self {
        Self {
            threshold,
            expires_at: Instant::now() + ttl,
            shares: Vec::new(),
        }
    }

    /// Create a vault with the default 24-hour TTL.
    pub fn with_default_ttl(threshold: u8) -> Self {
        Self::new(threshold, DEFAULT_VAULT_TTL)
    }

    /// Whether the vault TTL has elapsed.
    pub fn is_expired(&self) -> bool {
        Instant::now() >= self.expires_at
    }

    /// Deposit an opened share. Expired vaults reject deposits.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::VaultUnavailable`] when expired.
    pub fn deposit(&mut self, share: RecoveryShare) -> Result<(), CryptoError> {
        if self.is_expired() {
            self.clear();
            return Err(CryptoError::VaultUnavailable);
        }
        self.shares.push(share);
        Ok(())
    }

    /// Attempt recovery when at least `threshold` shares are present.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::VaultUnavailable`] if expired, or share recovery errors.
    pub fn try_recover(&self) -> Result<Identity, CryptoError> {
        if self.is_expired() {
            return Err(CryptoError::VaultUnavailable);
        }
        Identity::combine_shares(&self.shares, self.threshold)
    }

    /// Drop all deposited shares.
    pub fn clear(&mut self) {
        self.shares.clear();
    }

    /// Number of shares currently deposited.
    pub fn share_count(&self) -> usize {
        self.shares.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn vault_recovers_with_threshold() {
        let identity = Identity::generate().expect("gen");
        let shares = identity.split_shares(5, 3).expect("split");
        let mut vault = RecoveryVault::new(3, Duration::from_secs(60));
        for share in shares.into_iter().take(3) {
            vault.deposit(share).expect("deposit");
        }
        let restored = vault.try_recover().expect("recover");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn expired_vault_rejects() {
        let identity = Identity::generate().expect("gen");
        let shares = identity.split_shares(5, 3).expect("split");
        let mut vault = RecoveryVault::new(3, Duration::from_millis(1));
        thread::sleep(Duration::from_millis(5));
        assert!(vault.is_expired());
        assert_eq!(
            vault.deposit(shares[0].clone()).unwrap_err(),
            CryptoError::VaultUnavailable
        );
        assert_eq!(vault.share_count(), 0);
        assert_eq!(
            vault.try_recover().unwrap_err(),
            CryptoError::VaultUnavailable
        );
    }

    #[test]
    fn default_ttl_vault_is_not_expired() {
        let vault = RecoveryVault::with_default_ttl(3);
        assert!(!vault.is_expired());
        assert_eq!(vault.share_count(), 0);
    }
}
