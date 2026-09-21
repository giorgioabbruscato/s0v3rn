//! Local persistence for sealed SovereignChat identities.
//!
//! # Security
//!
//! Store only [`SealedIdentity`] bytes. Never persist plaintext keys or PINs.

#![deny(missing_docs)]

mod error;
mod keystore;
mod memory;
mod os_keyring;

pub use error::StorageError;
pub use keystore::IdentityKeyStore;
pub use memory::MemoryIdentityStore;
pub use os_keyring::OsKeyringStore;
