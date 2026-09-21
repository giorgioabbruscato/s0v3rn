//! Cryptographic primitives and identity for SovereignChat.
//!
//! # Security
//!
//! All secret material must be generated with a CSPRNG. Private keys, mnemonics,
//! and shares are zeroized on drop and must never be logged.

#![deny(missing_docs)]

mod error;
mod guardian;
mod identity;
mod master;
mod mnemonic;
mod public_id;
mod seal;
mod shamir;
mod vault;

pub use error::CryptoError;
pub use guardian::{open_share, seal_share_for_guardian, SealedGuardianShare};
pub use identity::Identity;
pub use master::{MasterKey, PinSalt};
pub use mnemonic::MnemonicLength;
pub use public_id::verifying_key_from_public_id;
pub use seal::SealedIdentity;
pub use shamir::RecoveryShare;
pub use vault::RecoveryVault;
