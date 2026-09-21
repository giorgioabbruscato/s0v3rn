//! Shamir secret sharing over identity master entropy.

use std::fmt;

use rand::rngs::OsRng;
use sharks::{Share, Sharks};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::CryptoError;

/// One Shamir share of master entropy (opaque bytes).
///
/// # Security
///
/// A share is secret material. Never log share bytes.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct RecoveryShare {
    bytes: Vec<u8>,
}

impl fmt::Debug for RecoveryShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecoveryShare([redacted])")
    }
}

impl RecoveryShare {
    /// Borrow the serialized share bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub(crate) fn from_sharks_share(share: &Share) -> Self {
        Self {
            bytes: Vec::from(share),
        }
    }

    pub(crate) fn to_sharks_share(&self) -> Result<Share, CryptoError> {
        Share::try_from(self.bytes.as_slice()).map_err(|_| CryptoError::ShareRecoveryFailed)
    }
}

pub(crate) fn split(secret: &[u8], n: u8, k: u8) -> Result<Vec<RecoveryShare>, CryptoError> {
    if k < 2 || n < k {
        return Err(CryptoError::InvalidParameter);
    }
    let sharks = Sharks(k);
    let mut rng = OsRng;
    let shares: Vec<RecoveryShare> = sharks
        .dealer_rng(secret, &mut rng)
        .take(usize::from(n))
        .map(|s| RecoveryShare::from_sharks_share(&s))
        .collect();
    Ok(shares)
}

pub(crate) fn combine(shares: &[RecoveryShare], k: u8) -> Result<Vec<u8>, CryptoError> {
    if shares.len() < usize::from(k) {
        return Err(CryptoError::ShareRecoveryFailed);
    }
    let sharks = Sharks(k);
    let parsed: Result<Vec<Share>, CryptoError> =
        shares.iter().map(RecoveryShare::to_sharks_share).collect();
    let parsed = parsed?;
    sharks
        .recover(&parsed)
        .map_err(|_| CryptoError::ShareRecoveryFailed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Identity;

    #[test]
    fn threshold_three_of_five() {
        let identity = Identity::generate().expect("gen");
        let shares = identity.split_shares(5, 3).expect("split");
        assert_eq!(shares.len(), 5);
        assert_eq!(
            Identity::combine_shares(&shares[..2], 3).unwrap_err(),
            CryptoError::ShareRecoveryFailed
        );
        let restored = Identity::combine_shares(&shares[..3], 3).expect("combine");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn rejects_bad_params() {
        let identity = Identity::generate().expect("gen");
        assert_eq!(
            identity.split_shares(2, 3).unwrap_err(),
            CryptoError::InvalidParameter
        );
    }

    #[test]
    fn debug_is_redacted() {
        let identity = Identity::generate().expect("gen");
        let shares = identity.split_shares(5, 3).expect("split");
        let rendered = format!("{:?}", shares[0]);
        assert!(rendered.contains("redacted"));
    }

    #[test]
    fn invalid_share_bytes_fail_combine() {
        let bad = RecoveryShare::from_bytes(vec![1]);
        assert_eq!(
            combine(&[bad], 3).unwrap_err(),
            CryptoError::ShareRecoveryFailed
        );
    }
}
