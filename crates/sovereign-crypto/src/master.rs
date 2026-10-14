//! Master entropy, PIN salt, and PIN-derived master keys.
//!
//! Argon2id parameters are versioned (TASK-100). New seals use v2; v1 remains
//! for opening existing sealed blobs.

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::CryptoError;

const HKDF_SALT: &[u8] = b"SovereignChat_v1";
const INFO_ED25519: &[u8] = b"ed25519-seed";
const INFO_X25519: &[u8] = b"x25519-seed";

/// Argon2id parameter set bound to a sealed-identity version byte (TASK-100).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinKdfParams {
    /// Matches [`crate::SealedIdentity`] version byte (`1` = legacy, `2` = current).
    pub seal_version: u8,
    /// Memory cost in KiB.
    pub memory_kib: u32,
    /// Time / iterations.
    pub iterations: u32,
    /// Parallelism (lanes). Fixed at 1 for mobile predictability.
    pub parallelism: u32,
}

/// Legacy params (pre-TASK-100): 19 MiB, t=2, p=1 — RFC 9106 second option.
pub const PIN_KDF_V1: PinKdfParams = PinKdfParams {
    seal_version: 1,
    memory_kib: 19 * 1024,
    iterations: 2,
    parallelism: 1,
};

/// Current params for **new** seals (TASK-100): 32 MiB, t=3, p=1.
///
/// ~2–3× cost vs v1 for offline guessing; still interactive on mid-range phones
/// when combined with TASK-088 lockout. See `_config/crypto-security.md`.
pub const PIN_KDF_V2: PinKdfParams = PinKdfParams {
    seal_version: 2,
    memory_kib: 32 * 1024,
    iterations: 3,
    parallelism: 1,
};

/// Params used when creating new sealed identities.
pub const PIN_KDF_CURRENT: PinKdfParams = PIN_KDF_V2;

impl PinKdfParams {
    /// Resolve KDF params from a sealed blob version byte.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::AeadFailed`] for unknown versions (same as corrupt seal).
    pub fn for_seal_version(version: u8) -> Result<Self, CryptoError> {
        match version {
            1 => Ok(PIN_KDF_V1),
            2 => Ok(PIN_KDF_V2),
            _ => Err(CryptoError::AeadFailed),
        }
    }
}

/// Random salt for PIN → [`MasterKey`] derivation.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct PinSalt(pub(crate) [u8; 16]);

impl PinSalt {
    /// Generate a fresh 16-byte salt with the OS CSPRNG.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::RNGUnavailable`] if the OS CSPRNG fails.
    pub fn generate() -> Result<Self, CryptoError> {
        let mut salt = [0u8; 16];
        fill_csprng(&mut salt)?;
        Ok(Self(salt))
    }

    /// Borrow the raw salt bytes.
    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

/// Symmetric key that seals identity master entropy at rest.
///
/// # Security
///
/// Never log or display a `MasterKey`. Zeroized on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct MasterKey(pub(crate) [u8; 32]);

impl MasterKey {
    /// Derive a master key from a user PIN and salt using [`PIN_KDF_CURRENT`].
    ///
    /// Prefer [`Self::derive_from_pin_with_params`] when opening a versioned seal.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KdfFailed`] if Argon2 rejects the parameters.
    ///
    /// # Security
    ///
    /// PIN bytes are not retained. Prefer ≥6 digit PIN or passphrase; combine
    /// with UI lockout (TASK-088). Never log PIN or derived key.
    ///
    /// # Examples
    ///
    /// ```
    /// use sovereign_crypto::{MasterKey, PinSalt};
    ///
    /// let salt = PinSalt::generate().expect("salt");
    /// let key = MasterKey::derive_from_pin("test-pin", &salt).expect("kdf");
    /// let _ = key;
    /// ```
    pub fn derive_from_pin(pin: &str, salt: &PinSalt) -> Result<Self, CryptoError> {
        Self::derive_from_pin_with_params(pin, salt, &PIN_KDF_CURRENT)
    }

    /// Derive with an explicit parameter set (seal version migration / unseal).
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KdfFailed`] if Argon2 rejects the parameters.
    pub fn derive_from_pin_with_params(
        pin: &str,
        salt: &PinSalt,
        kdf: &PinKdfParams,
    ) -> Result<Self, CryptoError> {
        let params = Params::new(kdf.memory_kib, kdf.iterations, kdf.parallelism, Some(32))
            .map_err(|_| CryptoError::KdfFailed)?;
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut out = [0u8; 32];
        argon2
            .hash_password_into(pin.as_bytes(), salt.as_bytes(), &mut out)
            .map_err(|_| CryptoError::KdfFailed)?;
        Ok(Self(out))
    }

    pub(crate) fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

pub(crate) fn fill_csprng(buf: &mut [u8]) -> Result<(), CryptoError> {
    getrandom::getrandom(buf).map_err(crate::identity::map_getrandom_error)
}

pub(crate) fn derive_child_seed(master: &[u8], info: &[u8]) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha256>::new(Some(HKDF_SALT), master);
    let mut out = [0u8; 32];
    hk.expand(info, &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

pub(crate) fn derive_ed25519_seed(master: &[u8]) -> Result<[u8; 32], CryptoError> {
    derive_child_seed(master, INFO_ED25519)
}

pub(crate) fn derive_x25519_seed(master: &[u8]) -> Result<[u8; 32], CryptoError> {
    derive_child_seed(master, INFO_X25519)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn pin_derivation_is_deterministic() {
        let salt = PinSalt([9u8; 16]);
        let a = MasterKey::derive_from_pin("pin", &salt).expect("a");
        let b = MasterKey::derive_from_pin("pin", &salt).expect("b");
        assert_eq!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn different_pins_differ() {
        let salt = PinSalt([9u8; 16]);
        let a = MasterKey::derive_from_pin("aaa", &salt).expect("a");
        let b = MasterKey::derive_from_pin("bbb", &salt).expect("b");
        assert_ne!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn pin_salt_generate_works() {
        let salt = PinSalt::generate().expect("salt");
        assert_eq!(salt.as_bytes().len(), 16);
    }

    #[test]
    fn v1_and_v2_params_differ_for_same_pin() {
        let salt = PinSalt([9u8; 16]);
        let v1 = MasterKey::derive_from_pin_with_params("pin", &salt, &PIN_KDF_V1).unwrap();
        let v2 = MasterKey::derive_from_pin_with_params("pin", &salt, &PIN_KDF_V2).unwrap();
        assert_ne!(v1.as_bytes(), v2.as_bytes());
    }

    #[test]
    fn current_is_v2() {
        assert_eq!(PIN_KDF_CURRENT, PIN_KDF_V2);
        assert_eq!(PinKdfParams::for_seal_version(2).unwrap(), PIN_KDF_V2);
        assert_eq!(PinKdfParams::for_seal_version(1).unwrap(), PIN_KDF_V1);
        assert!(PinKdfParams::for_seal_version(99).is_err());
    }

    /// Host timing guard — v2 must stay interactive (CI / laptop soft bound).
    /// Device-lab numbers live in verify-notes-task-100.md.
    #[test]
    fn v2_derive_under_two_seconds_on_host() {
        let salt = PinSalt([7u8; 16]);
        let start = Instant::now();
        let _ = MasterKey::derive_from_pin_with_params("bench-pin", &salt, &PIN_KDF_V2).unwrap();
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 2000,
            "v2 KDF took {:?}; expected < 2s on CI host",
            elapsed
        );
    }
}
