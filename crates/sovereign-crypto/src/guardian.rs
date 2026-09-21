//! Seal Shamir shares to a guardian X25519 public key.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use crate::master::fill_csprng;
use crate::shamir::RecoveryShare;
use crate::CryptoError;

/// Share ciphertext sealed to a guardian's X25519 key.
#[derive(Clone)]
pub struct SealedGuardianShare {
    ephemeral_pk: [u8; 32],
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl SealedGuardianShare {
    /// Ephemeral X25519 public key used for ECDH.
    pub fn ephemeral_public(&self) -> &[u8; 32] {
        &self.ephemeral_pk
    }
}

/// Seal a recovery share to `guardian_pk` using ephemeral ECDH + AES-256-GCM.
///
/// # Errors
///
/// Returns [`CryptoError::AeadFailed`] or [`CryptoError::RNGUnavailable`].
///
/// # Security
///
/// Only the guardian's X25519 secret can open the share.
pub fn seal_share_for_guardian(
    share: &RecoveryShare,
    guardian_pk: &PublicKey,
) -> Result<SealedGuardianShare, CryptoError> {
    let mut eph_seed = [0u8; 32];
    fill_csprng(&mut eph_seed)?;
    let ephemeral = StaticSecret::from(eph_seed);
    eph_seed.zeroize();
    let ephemeral_pk = PublicKey::from(&ephemeral);
    let shared = ephemeral.diffie_hellman(guardian_pk);
    let mut key_bytes = [0u8; 32];
    key_bytes.copy_from_slice(shared.as_bytes());
    let cipher = Aes256Gcm::new_from_slice(&key_bytes).map_err(|_| CryptoError::AeadFailed)?;
    key_bytes.zeroize();
    let mut nonce = [0u8; 12];
    fill_csprng(&mut nonce)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), share.as_bytes())
        .map_err(|_| CryptoError::AeadFailed)?;
    Ok(SealedGuardianShare {
        ephemeral_pk: ephemeral_pk.to_bytes(),
        nonce,
        ciphertext,
    })
}

/// Open a sealed share with the guardian's static X25519 secret.
///
/// # Errors
///
/// Returns [`CryptoError::AeadFailed`] if the secret does not match.
pub fn open_share(
    sealed: &SealedGuardianShare,
    guardian_sk: &StaticSecret,
) -> Result<RecoveryShare, CryptoError> {
    let ephemeral_pk = PublicKey::from(sealed.ephemeral_pk);
    let shared = guardian_sk.diffie_hellman(&ephemeral_pk);
    let mut key_bytes = [0u8; 32];
    key_bytes.copy_from_slice(shared.as_bytes());
    let cipher = Aes256Gcm::new_from_slice(&key_bytes).map_err(|_| CryptoError::AeadFailed)?;
    key_bytes.zeroize();
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&sealed.nonce), sealed.ciphertext.as_ref())
        .map_err(|_| CryptoError::AeadFailed)?;
    Ok(RecoveryShare::from_bytes(plaintext))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Identity;

    #[test]
    fn guardian_seal_round_trip() {
        let identity = Identity::generate().expect("gen");
        let guardian = Identity::generate().expect("guardian");
        let shares = identity.split_shares(5, 3).expect("split");
        let sealed = seal_share_for_guardian(&shares[0], guardian.x25519_public()).expect("seal");
        let opened = open_share(&sealed, guardian.x25519_secret()).expect("open");
        assert_eq!(opened.as_bytes(), shares[0].as_bytes());
    }

    #[test]
    fn wrong_guardian_fails() {
        let identity = Identity::generate().expect("gen");
        let guardian = Identity::generate().expect("guardian");
        let impostor = Identity::generate().expect("impostor");
        let shares = identity.split_shares(5, 3).expect("split");
        let sealed = seal_share_for_guardian(&shares[0], guardian.x25519_public()).expect("seal");
        assert_eq!(
            open_share(&sealed, impostor.x25519_secret()).unwrap_err(),
            CryptoError::AeadFailed
        );
    }
}
