//! AEAD seal of identity master entropy under a [`MasterKey`].
//!
//! Version byte selects Argon2id params (TASK-100): `1` = legacy 19 MiB/t=2,
//! `2` = current 32 MiB/t=3. Layout unchanged: `version || salt || nonce || ct`.

use std::fmt;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use zeroize::Zeroize;

use crate::master::{fill_csprng, MasterKey, PinSalt, PIN_KDF_CURRENT};
use crate::CryptoError;

/// Current sealed-identity version (writes). Matches [`PIN_KDF_CURRENT`].
pub const SEAL_VERSION_CURRENT: u8 = PIN_KDF_CURRENT.seal_version;

/// Opaque sealed identity blob (PIN salt + nonce + ciphertext).
///
/// # Security
///
/// Treat as sensitive. Never log the ciphertext in production diagnostics that
/// leave the device.
#[derive(Clone)]
pub struct SealedIdentity {
    version: u8,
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
    /// Seal format / KDF version byte (`1` or `2`).
    pub fn version(&self) -> u8 {
        self.version
    }

    /// PIN salt embedded in this sealed blob.
    pub fn pin_salt(&self) -> &PinSalt {
        &self.salt
    }

    /// Serialize to bytes: `version || salt(16) || nonce(12) || ciphertext`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1 + 16 + 12 + self.ciphertext.len());
        out.push(self.version);
        out.extend_from_slice(self.salt.as_bytes());
        out.extend_from_slice(&self.nonce);
        out.extend_from_slice(&self.ciphertext);
        out
    }

    /// Parse bytes produced by [`SealedIdentity::to_bytes`].
    ///
    /// Accepts version `1` (legacy KDF) and `2` (current KDF).
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::AeadFailed`] on truncated or version-mismatched input.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CryptoError> {
        if bytes.len() < 1 + 16 + 12 + 16 {
            return Err(CryptoError::AeadFailed);
        }
        let version = bytes[0];
        if version != 1 && version != 2 {
            return Err(CryptoError::AeadFailed);
        }
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&bytes[1..17]);
        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&bytes[17..29]);
        Ok(Self {
            version,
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
    seal_master_versioned(master, key, salt, SEAL_VERSION_CURRENT)
}

pub(crate) fn seal_master_versioned(
    master: &[u8],
    key: &MasterKey,
    salt: PinSalt,
    version: u8,
) -> Result<SealedIdentity, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes()).map_err(|_| CryptoError::AeadFailed)?;
    let mut nonce = [0u8; 12];
    fill_csprng(&mut nonce)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), master)
        .map_err(|_| CryptoError::AeadFailed)?;
    Ok(SealedIdentity {
        version,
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
    use crate::master::{MasterKey, PIN_KDF_V1};
    use crate::Identity;

    #[test]
    fn sealed_bytes_round_trip() {
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        assert_eq!(sealed.version(), SEAL_VERSION_CURRENT);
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
    fn legacy_v1_blob_still_unseals() {
        let master = [42u8; 32];
        let salt = crate::PinSalt::generate().expect("salt");
        let key = MasterKey::derive_from_pin_with_params("legacy-pin", &salt, &PIN_KDF_V1)
            .expect("kdf");
        let sealed = seal_master_versioned(&master, &key, salt, 1).expect("seal");
        assert_eq!(sealed.version(), 1);
        // Wrong params (v2) must fail AEAD.
        let wrong = MasterKey::derive_from_pin("legacy-pin", sealed.pin_salt()).expect("v2 kdf");
        assert!(unseal_master(&sealed, &wrong).is_err());
        // Version-aware unseal path via Identity.
        let restored = Identity::unseal_with_pin(&sealed, "legacy-pin").expect("unseal");
        assert!(restored.public_id().starts_with("Sov_"));
        assert!((45..=55).contains(&restored.public_id().len()));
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
        let salt = crate::PinSalt::generate().expect("salt");
        let key = crate::MasterKey::derive_from_pin("pin", &salt).expect("key");
        let sealed = seal_master(&[1u8; 8], &key, salt).expect("seal");
        assert_eq!(unseal_master(&sealed, &key).unwrap_err(), CryptoError::AeadFailed);
    }
}
