//! Protocol helpers for SovereignChat (send path, envelopes).
//!
//! Depends only on [`sovereign_crypto`]. No network I/O.
//!
//! # Security
//!
//! Peer identifiers and challenges must be opaque. Never put PII into send
//! requests. Cryptography stays in `sovereign-crypto`.

#![deny(missing_docs)]

mod error;
pub mod send;

pub use error::ProtocolError;
pub use send::{MessageSender, PowProtectedEnvelope, SendRequest, SendResult};
