//! Typed errors for `sovereign-crypto`.
//!
//! Error messages must never include private keys, seeds, mnemonics, or shares.

use thiserror::Error;

/// Failures from cryptographic operations in this crate.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CryptoError {
    /// The operating-system CSPRNG could not provide entropy.
    #[error("secure random number generator unavailable")]
    RNGUnavailable,

    /// An internal invariant about public ID encoding was violated.
    #[error("public identity encoding invariant failed")]
    PublicIdInvariant,

    /// HKDF or PIN KDF failed.
    #[error("key derivation failed")]
    KdfFailed,

    /// AEAD seal or open failed (wrong key, corrupt ciphertext, etc.).
    #[error("authenticated encryption failed")]
    AeadFailed,

    /// BIP-39 mnemonic was invalid or checksum failed.
    #[error("invalid recovery mnemonic")]
    InvalidMnemonic,

    /// Shamir parameters or share set cannot recover the secret.
    #[error("secret sharing recovery failed")]
    ShareRecoveryFailed,

    /// Recovery vault TTL elapsed or vault is empty.
    #[error("recovery vault unavailable")]
    VaultUnavailable,

    /// Caller supplied invalid lengths or thresholds.
    #[error("invalid cryptographic parameter")]
    InvalidParameter,

    /// Signature verification failed (e.g. signed pre-key / MITM).
    #[error("signature verification failed")]
    SignatureFailed,

    /// Session / ratchet desynchronization that cannot be repaired locally.
    #[error("session resynchronization failed")]
    SessionFailed,
}
