//! Cryptographic primitives and identity for SovereignChat.
//!
//! # Security
//!
//! All secret material must be generated with a CSPRNG. Private keys, mnemonics,
//! and shares are zeroized on drop and must never be logged. See
//! `_config/crypto-security.md` for threat notes and operator guidance.
//!
//! # Flutter / FFI
//!
//! Call these APIs from Rust (or thin FFI). Do not reimplement cryptography in
//! Dart—see `_config/ffi-flutter-identity.md`.
//!
//! # Examples
//!
//! End-to-end identity lifecycle (generate → PIN seal → mnemonic → Shamir vault):
//!
//! ```
//! use std::time::Duration;
//! use sovereign_crypto::{Identity, MnemonicLength, RecoveryVault};
//!
//! let identity = Identity::generate().expect("osrng");
//! assert!(identity.public_id().starts_with("Sov_"));
//!
//! let sealed = identity.seal_with_pin("correct-pin").expect("seal");
//! let unlocked = Identity::unseal_with_pin(&sealed, "correct-pin").expect("unseal");
//! assert_eq!(identity.public_id(), unlocked.public_id());
//!
//! let phrase = identity.to_mnemonic(MnemonicLength::Words24).expect("mnemonic");
//! let from_seed = Identity::from_mnemonic(&phrase).expect("restore");
//! assert_eq!(identity.public_id(), from_seed.public_id());
//!
//! let shares = identity.split_shares(5, 3).expect("split");
//! let mut vault = RecoveryVault::new(3, Duration::from_secs(60));
//! for share in shares.into_iter().take(3) {
//!     vault.deposit(share).expect("deposit");
//! }
//! let recovered = vault.try_recover().expect("recover");
//! assert_eq!(identity.public_id(), recovered.public_id());
//! ```

#![deny(missing_docs)]

pub mod antispam;
pub mod device_sync;
mod error;
pub mod files;
pub mod group;
mod guardian;
mod identity;
mod master;
mod mnemonic;
pub mod pow;
pub mod prekey;
pub mod ratchet;
mod public_id;
mod safety;
mod seal;
pub mod session_store;
mod shamir;
mod vault;
pub mod x3dh;

pub use antispam::{
    behavioral_fingerprint, RateLimitDecision, SpamReportBook, StrangerRateLimiter,
};
pub use device_sync::{
    accept_offer, decode_response, encode_response, merge_sync, DeviceChannelKey, DeviceId,
    DeviceRegistry, LinkedDevice, PairingOffer, PairingResponse, SyncRecord, DEFAULT_PAIRING_TTL,
    SYNC_ACCEPTANCE_WINDOW,
};
pub use error::CryptoError;
pub use files::{
    decrypt_file, derive_file_key, encrypt_file, encrypt_file_as_tier, encrypt_file_with_progress,
    erase_large, erase_medium, recover_large, recover_medium, EncryptedChunk, EncryptedFile,
    FileTier, CHUNK_LARGE, CHUNK_MEDIUM, TIER_MEDIUM_MAX, TIER_SMALL_MAX,
};
pub use group::{Group, GroupMessage, MemberId, EPOCH_MSG_LIMIT, MAX_GROUP_MEMBERS};
pub use guardian::{open_share, seal_share_for_guardian, SealedGuardianShare};
pub use identity::Identity;
pub use master::{MasterKey, PinKdfParams, PinSalt, PIN_KDF_CURRENT, PIN_KDF_V1, PIN_KDF_V2};
pub use mnemonic::MnemonicLength;
pub use public_id::verifying_key_from_public_id;
pub use pow::{
    benchmark_hashes_per_sec, calculate_pow_difficulty, PowChallenge, PowSolution, BASE_DIFFICULTY,
    MAX_DIFFICULTY, MIN_DIFFICULTY,
};
pub use ratchet::{RatchetMessage, Session, RATCHET_WIRE_MAGIC};
pub use session_store::{open_session, seal_session};
pub use prekey::{
    OneTimePreKey, PreKeyBundle, PreKeySecrets, SignedPreKey, DEFAULT_OPK_COUNT, DEFAULT_SPK_COUNT,
    OPK_REPLENISH_THRESHOLD,
};
pub use safety::SafetyNumber;
pub use seal::SealedIdentity;
pub use shamir::RecoveryShare;
pub use vault::RecoveryVault;
pub use x3dh::{initiate as x3dh_initiate, respond as x3dh_respond, reject_mitm, X3DHInitiation};
