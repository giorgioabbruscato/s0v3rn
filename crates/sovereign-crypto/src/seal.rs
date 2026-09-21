//! AEAD seal of identity master entropy under a [`MasterKey`].

use std::fmt;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use zeroize::Zeroize;

use crate::master::{fill_csprng, MasterKey, PinSalt};
use crate::CryptoError;

const VERSION: u8 = 1;

/// Opaque sealed identity blob (PIN salt + nonce + ciphertext).
///
/// # Security
///
/// Treat as sensitive. Never log the ciphertext in production diagnostics that
/// leave the device.
#[derive(Clone)]
pub struct SealedIdentity {
    salt: PinSalt,
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl fmt::Debug for SealedIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SealedIdentity([redacted])")
    }
}

impl SealedIdentity {
    /// PIN salt embedded in this sealed blob.
    pub fn pin_salt(&self) -> &PinSalt {
        &self.salt
    }

    /// Serialize to bytes: `version || salt(16) || nonce(12) || ciphertext`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1 + 16 + 12 + self.ciphertext.len());
        out.push(VERSION);
        out.extend_from_slice(self.salt.as_bytes());
        out.extend_from_slice(&self.nonce);
        out.extend_from_slice(&self.ciphertext);
        out
    }

    /// Parse bytes produced by [`SealedIdentity::to_bytes`].
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::AeadFailed`] on truncated or version-mismatched input.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CryptoError> {
        if bytes.len() < 1 + 16 + 12 + 16 {
            return Err(CryptoError::AeadFailed);
        }
        if bytes[0] != VERSION {
            return Err(CryptoError::AeadFailed);
        }
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[1..17]);
        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&bytes[17..29]);
        Ok(Self {
            salt: PinSalt(salt),
            nonce,
            ciphertext: bytes[29..].to_vec(),
        })
    }
}

pub(crate) fn seal_master(
    master: &[u8],
    key: &MasterKey,
    salt: PinSalt,
) -> Result<SealedIdentity, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes()).map_err(|_| CryptoError::AeadFailed)?;
    let mut nonce = [0u8; 12];
    fill_csprng(&mut nonce)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), master)
        .map_err(|_| CryptoError::AeadFailed)?;
    Ok(SealedIdentity {
        salt,
        nonce,
        ciphertext,
    })
}

pub(crate) fn unseal_master(
    sealed: &SealedIdentity,
    key: &MasterKey,
) -> Result<Vec<u8>, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes()).map_err(|_| CryptoError::AeadFailed)?;
    let mut plaintext = cipher
        .decrypt(Nonce::from_slice(&sealed.nonce), sealed.ciphertext.as_ref())
        .map_err(|_| CryptoError::AeadFailed)?;
    if plaintext.len() != 16 && plaintext.len() != 32 {
        plaintext.zeroize();
        return Err(CryptoError::AeadFailed);
    }
    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Identity;

    #[test]
    fn sealed_bytes_round_trip() {
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        let bytes = sealed.to_bytes();
        let parsed = SealedIdentity::from_bytes(&bytes).expect("parse");
        let restored = Identity::unseal_with_pin(&parsed, "pin").expect("unseal");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn from_bytes_rejects_short() {
        assert_eq!(
            SealedIdentity::from_bytes(&[0, 1, 2]).unwrap_err(),
            CryptoError::AeadFailed
        );
    }

    #[test]
    fn from_bytes_rejects_bad_version() {
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        let mut bytes = sealed.to_bytes();
        bytes[0] = 99;
        assert_eq!(
            SealedIdentity::from_bytes(&bytes).unwrap_err(),
            CryptoError::AeadFailed
        );
    }

    #[test]
    fn debug_is_redacted() {
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        let rendered = format!("{sealed:?}");
        assert!(rendered.contains("redacted"));
        assert!(!rendered.contains("pin"));
    }

    #[test]
    fn unseal_rejects_wrong_plaintext_length_via_corrupt_cipher() {
        // Construct a sealed blob that decrypts under a known key to wrong length
        // by sealing non-identity plaintext through the same AEAD helpers.
        let salt = crate::PinSalt::generate().expect("salt");
        let key = crate::MasterKey::derive_from_pin("pin", &salt).expect("key");
        let sealed = seal_master(&[1u8; 8], &key, salt).expect("seal");
        assert_eq!(unseal_master(&sealed, &key).unwrap_err(), CryptoError::AeadFailed);
    }
}
