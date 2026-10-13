//! Network-layer errors without secret material.

use thiserror::Error;

/// Failures building or peeling onion packets / routes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NetworkError {
    /// Bad hop count, payload size, or packet length.
    #[error("invalid network parameter")]
    InvalidParameter,

    /// AEAD open failed (wrong hop key or corrupt packet).
    #[error("onion layer decryption failed")]
    DecryptFailed,

    /// RNG unavailable.
    #[error("secure random number generator unavailable")]
    RngUnavailable,
}
