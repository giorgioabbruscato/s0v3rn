//! Typed storage errors (no secrets in messages).

use thiserror::Error;

/// Failures from identity key persistence.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StorageError {
    /// No sealed identity for the requested public ID.
    #[error("sealed identity not found")]
    NotFound,

    /// Backend could not complete the operation.
    #[error("identity key store backend failure")]
    Backend,

    /// Stored bytes were not a valid sealed identity.
    #[error("stored identity blob corrupt")]
    CorruptBlob,

    /// Caller supplied an invalid argument.
    #[error("invalid storage parameter")]
    InvalidParameter,
}
