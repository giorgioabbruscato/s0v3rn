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

    /// Live IPFS HTTP API peer unreachable or connection failed.
    #[error("ipfs peer unreachable")]
    IpfsUnreachable,

    /// Live IPFS request timed out.
    #[error("ipfs request timed out")]
    IpfsTimeout,

    /// Live IPFS returned an unexpected status or body (no payload logged).
    #[error("ipfs unexpected response")]
    IpfsUnexpectedResponse,
}
