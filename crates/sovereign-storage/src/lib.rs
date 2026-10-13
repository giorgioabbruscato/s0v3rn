//! Local persistence for sealed SovereignChat identities.
//!
//! # Security
//!
//! Store only [`SealedIdentity`] bytes. Never persist plaintext keys or PINs.

#![deny(missing_docs)]

mod error;
pub mod ipfs;
mod keystore;
pub mod local_db;
mod memory;
mod os_keyring;

pub use error::StorageError;
pub use ipfs::{IpfsStore, IpfsStub, LiveIpfsClient, DEFAULT_FILE_TTL};
pub use keystore::IdentityKeyStore;
pub use local_db::{client_local_db_policy, ClientLocalDbPolicy};
pub use memory::MemoryIdentityStore;
pub use os_keyring::OsKeyringStore;
