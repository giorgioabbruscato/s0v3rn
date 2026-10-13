//! Protocol-layer errors (no secrets in messages).

use thiserror::Error;

/// Failures preparing or validating outbound messages.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    /// Caller supplied empty peer id or payload.
    #[error("invalid send parameter")]
    InvalidParameter,

    /// Underlying crypto / PoW / rate-limit rejection.
    #[error("crypto send path failed")]
    CryptoFailed,
}
