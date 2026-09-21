//! In-memory identity store for tests and ephemeral sessions.

use std::collections::HashMap;
use std::sync::Mutex;

use sovereign_crypto::SealedIdentity;

use crate::keystore::IdentityKeyStore;
use crate::StorageError;

/// Process-local sealed identity map (not durable across restarts).
#[derive(Debug, Default)]
pub struct MemoryIdentityStore {
    inner: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryIdentityStore {
    /// Create an empty store.
    ///
    /// # Examples
    ///
    /// ```
    /// use sovereign_crypto::Identity;
    /// use sovereign_storage::{IdentityKeyStore, MemoryIdentityStore};
    ///
    /// let store = MemoryIdentityStore::new();
    /// let identity = Identity::generate().expect("gen");
    /// let sealed = identity.seal_with_pin("pin").expect("seal");
    /// store.save(identity.public_id(), &sealed).expect("save");
    /// let loaded = store.load(identity.public_id()).expect("load");
    /// let restored = Identity::unseal_with_pin(&loaded, "pin").expect("unseal");
    /// assert_eq!(identity.public_id(), restored.public_id());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }
}

impl IdentityKeyStore for MemoryIdentityStore {
    fn save(&self, public_id: &str, sealed: &SealedIdentity) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().map_err(|_| StorageError::Backend)?;
        guard.insert(public_id.to_string(), sealed.to_bytes());
        Ok(())
    }

    fn load(&self, public_id: &str) -> Result<SealedIdentity, StorageError> {
        let guard = self.inner.lock().map_err(|_| StorageError::Backend)?;
        let bytes = guard.get(public_id).ok_or(StorageError::NotFound)?;
        SealedIdentity::from_bytes(bytes).map_err(|_| StorageError::CorruptBlob)
    }

    fn delete(&self, public_id: &str) -> Result<(), StorageError> {
        let mut guard = self.inner.lock().map_err(|_| StorageError::Backend)?;
        guard.remove(public_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_crypto::Identity;

    #[test]
    fn save_load_delete() {
        let store = MemoryIdentityStore::new();
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("pin").expect("seal");
        store.save(identity.public_id(), &sealed).expect("save");
        let loaded = store.load(identity.public_id()).expect("load");
        assert_eq!(
            Identity::unseal_with_pin(&loaded, "pin")
                .expect("unseal")
                .public_id(),
            identity.public_id()
        );
        store.delete(identity.public_id()).expect("delete");
        assert_eq!(
            store.load(identity.public_id()).unwrap_err(),
            StorageError::NotFound
        );
    }
}
