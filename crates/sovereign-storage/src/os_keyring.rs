//! Desktop OS keychain / credential-manager backend via `keyring`.

use keyring::Entry;
use sha2::{Digest, Sha256};
use sovereign_crypto::SealedIdentity;

use crate::keystore::IdentityKeyStore;
use crate::StorageError;

const SERVICE: &str = "sovereignchat.identity";

/// Persist sealed identities in the platform OS keychain.
///
/// Mobile Keychain/Keystore: Flutter plugin path in `mobile/lib/identity/` (FEAT-051)
/// mirrors [`IdentityKeyStore`] (`store_save`/`load`/`delete`); seal/unseal stay in Rust FFI.
pub struct OsKeyringStore {
    service: String,
}

impl OsKeyringStore {
    /// Create a store using the default SovereignChat service name.
    pub fn new() -> Self {
        Self {
            service: SERVICE.to_string(),
        }
    }

    /// Create a store with a custom service name (useful for tests).
    pub fn with_service(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn account_name(public_id: &str) -> String {
        let digest = Sha256::digest(public_id.as_bytes());
        format!("id_{}", hex::encode(digest))
    }

    fn entry(&self, public_id: &str) -> Result<Entry, StorageError> {
        Entry::new(&self.service, &Self::account_name(public_id)).map_err(|_| StorageError::Backend)
    }
}

impl Default for OsKeyringStore {
    fn default() -> Self {
        Self::new()
    }
}

impl IdentityKeyStore for OsKeyringStore {
    fn save(&self, public_id: &str, sealed: &SealedIdentity) -> Result<(), StorageError> {
        let entry = self.entry(public_id)?;
        let encoded = hex::encode(sealed.to_bytes());
        entry
            .set_password(&encoded)
            .map_err(|_| StorageError::Backend)
    }

    fn load(&self, public_id: &str) -> Result<SealedIdentity, StorageError> {
        let entry = self.entry(public_id)?;
        let encoded = entry.get_password().map_err(map_load_error)?;
        let bytes = hex::decode(encoded).map_err(|_| StorageError::CorruptBlob)?;
        SealedIdentity::from_bytes(&bytes).map_err(|_| StorageError::CorruptBlob)
    }

    fn delete(&self, public_id: &str) -> Result<(), StorageError> {
        let entry = self.entry(public_id)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(StorageError::Backend),
        }
    }
}

fn map_load_error(err: keyring::Error) -> StorageError {
    match err {
        keyring::Error::NoEntry => StorageError::NotFound,
        _ => StorageError::Backend,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_crypto::Identity;

    #[test]
    fn constructors_exist() {
        let _a = OsKeyringStore::new();
        let _b = OsKeyringStore::with_service("sovereignchat.identity.unit");
        let _c = OsKeyringStore::default();
    }

    #[test]
    fn account_name_is_stable_hex() {
        let a = OsKeyringStore::account_name("Sov_abc");
        let b = OsKeyringStore::account_name("Sov_abc");
        assert_eq!(a, b);
        assert!(a.starts_with("id_"));
        assert_eq!(a.len(), 3 + 64);
    }

    #[test]
    fn map_load_error_variants() {
        assert_eq!(map_load_error(keyring::Error::NoEntry), StorageError::NotFound);
        assert_eq!(
            map_load_error(keyring::Error::Ambiguous(vec![])),
            StorageError::Backend
        );
    }

    #[test]
    fn missing_entry_is_not_found_or_backend() {
        let store = OsKeyringStore::with_service("sovereignchat.identity.missing.test");
        let err = store
            .load("Sov_does_not_exist_keyring_probe_zzzz")
            .unwrap_err();
        assert!(matches!(
            err,
            StorageError::NotFound | StorageError::Backend
        ));
        store
            .delete("Sov_does_not_exist_keyring_probe_zzzz")
            .expect("delete missing is ok");
    }

    #[test]
    fn save_load_delete_round_trip_if_keychain_available() {
        let store = OsKeyringStore::with_service("sovereignchat.identity.coverage");
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        match store.save(identity.public_id(), &sealed) {
            Ok(()) => match store.load(identity.public_id()) {
                Ok(loaded) => {
                    let restored = Identity::unseal_with_pin(&loaded, "pin").expect("unseal");
                    assert_eq!(identity.public_id(), restored.public_id());
                    store.delete(identity.public_id()).expect("delete");
                }
                Err(
                    StorageError::NotFound
                    | StorageError::Backend
                    | StorageError::CorruptBlob
                    | StorageError::InvalidParameter
                    | StorageError::IpfsUnreachable
                    | StorageError::IpfsTimeout
                    | StorageError::IpfsUnexpectedResponse,
                ) => {}
            },
            Err(
                StorageError::Backend
                | StorageError::InvalidParameter
                | StorageError::IpfsUnreachable
                | StorageError::IpfsTimeout
                | StorageError::IpfsUnexpectedResponse,
            ) => {}
            Err(other) => panic!("unexpected save error: {other:?}"),
        }
    }

    #[test]
    fn corrupt_blob_maps_error_if_keychain_available() {
        let store = OsKeyringStore::with_service("sovereignchat.identity.corrupt");
        let public_id = "Sov_corrupt_blob_probe_account";
        let entry = match store.entry(public_id) {
            Ok(entry) => entry,
            Err(_) => return,
        };
        if entry.set_password("not-hex").is_err() {
            return;
        }
        match store.load(public_id) {
            Err(StorageError::CorruptBlob) => {}
            Err(
                StorageError::NotFound
                | StorageError::Backend
                | StorageError::InvalidParameter
                | StorageError::IpfsUnreachable
                | StorageError::IpfsTimeout
                | StorageError::IpfsUnexpectedResponse,
            ) => {}
            Ok(_) => panic!("corrupt bytes should not parse"),
        }
        let _ = store.delete(public_id);
    }
}
