//! Trait for persisting sealed identities.

use sovereign_crypto::SealedIdentity;

use crate::StorageError;

/// Persist and load opaque sealed identity blobs keyed by public ID.
///
/// # Security
///
/// Implementations must not log blob contents.
pub trait IdentityKeyStore {
    /// Save or overwrite the sealed identity for `public_id`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Backend`] on platform failures.
    fn save(&self, public_id: &str, sealed: &SealedIdentity) -> Result<(), StorageError>;

    /// Load the sealed identity for `public_id`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::NotFound`] when missing, or backend/corrupt errors.
    fn load(&self, public_id: &str) -> Result<SealedIdentity, StorageError>;

    /// Delete any stored blob for `public_id` (idempotent).
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Backend`] on platform failures.
    fn delete(&self, public_id: &str) -> Result<(), StorageError>;
}
