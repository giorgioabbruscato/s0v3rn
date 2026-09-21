//! Master entropy, PIN salt, and PIN-derived master keys.

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::CryptoError;

const HKDF_SALT: &[u8] = b"SovereignChat_v1";
const INFO_ED25519: &[u8] = b"ed25519-seed";
const INFO_X25519: &[u8] = b"x25519-seed";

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
    /// Derive a master key from a user PIN and salt (Argon2id, fixed v1 params).
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KdfFailed`] if Argon2 rejects the parameters.
    ///
    /// # Security
    ///
    /// PIN bytes are not retained. Use a high-entropy PIN in production.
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
        let params = Params::new(19 * 1024, 2, 1, Some(32)).map_err(|_| CryptoError::KdfFailed)?;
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
}
