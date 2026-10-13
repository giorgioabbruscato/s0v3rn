//! In-memory pre-key directory (upload / download / OPK consume) for Sprint 4 Task 4.1.

use std::collections::{HashMap, HashSet};

use sovereign_crypto::{PreKeyBundle, OneTimePreKey};

use crate::NetworkError;

/// Opaque sovereign public id bytes (or UTF-8 `Sov_…` string as bytes).
pub type SovereignId = Vec<u8>;

/// Swarm-facing pre-key directory (local simulation; REST comes in Sprint 6).
#[derive(Debug, Default)]
pub struct PreKeyDirectory {
    bundles: HashMap<SovereignId, PreKeyBundle>,
    /// OPK ids already consumed (per sovereign id).
    used_opks: HashMap<SovereignId, HashSet<u32>>,
}

impl PreKeyDirectory {
    /// Empty directory.
    pub fn new() -> Self {
        Self::default()
    }

    /// Upload (replace) a verified pre-key bundle for `sovereign_id`.
    pub fn upload(&mut self, sovereign_id: SovereignId, bundle: PreKeyBundle) -> Result<(), NetworkError> {
        if sovereign_id.is_empty() {
            return Err(NetworkError::InvalidParameter);
        }
        bundle
            .verify_signatures()
            .map_err(|_| NetworkError::InvalidParameter)?;
        self.bundles.insert(sovereign_id, bundle);
        Ok(())
    }

    /// Download a bundle and verify SPK signatures.
    pub fn download(&self, sovereign_id: &[u8]) -> Result<PreKeyBundle, NetworkError> {
        let bundle = self
            .bundles
            .get(sovereign_id)
            .cloned()
            .ok_or(NetworkError::InvalidParameter)?;
        bundle
            .verify_signatures()
            .map_err(|_| NetworkError::InvalidParameter)?;
        Ok(bundle)
    }

    /// Mark an OPK as used and remove it from the published bundle (single-use).
    pub fn consume_opk(&mut self, sovereign_id: &[u8], opk_id: u32) -> Result<(), NetworkError> {
        let used = self.used_opks.entry(sovereign_id.to_vec()).or_default();
        if !used.insert(opk_id) {
            return Err(NetworkError::InvalidParameter); // already used
        }
        let bundle = self
            .bundles
            .get_mut(sovereign_id)
            .ok_or(NetworkError::InvalidParameter)?;
        let before = bundle.one_time_keys.len();
        bundle.one_time_keys.retain(|k: &OneTimePreKey| k.id != opk_id);
        if bundle.one_time_keys.len() == before {
            return Err(NetworkError::InvalidParameter);
        }
        Ok(())
    }

    /// Whether an OPK id was already consumed for this identity.
    pub fn opk_used(&self, sovereign_id: &[u8], opk_id: u32) -> bool {
        self.used_opks
            .get(sovereign_id)
            .map(|s| s.contains(&opk_id))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_crypto::{Identity, PreKeyBundle};

    #[test]
    fn upload_download_verify_and_consume_opk() {
        let bob = Identity::generate().unwrap();
        let (bundle, _) = PreKeyBundle::generate(&bob, 5, 1).unwrap();
        let id = bob.public_id().as_bytes().to_vec();
        let mut dir = PreKeyDirectory::new();
        dir.upload(id.clone(), bundle.clone()).unwrap();
        let got = dir.download(&id).unwrap();
        assert_eq!(got.one_time_keys.len(), 5);
        let opk = got.one_time_keys[0].id;
        dir.consume_opk(&id, opk).unwrap();
        assert!(dir.opk_used(&id, opk));
        assert!(dir.consume_opk(&id, opk).is_err());
        assert_eq!(dir.download(&id).unwrap().one_time_keys.len(), 4);
    }

    #[test]
    fn rejects_empty_id_and_missing() {
        let mut dir = PreKeyDirectory::new();
        let bob = Identity::generate().unwrap();
        let (bundle, _) = PreKeyBundle::generate(&bob, 1, 1).unwrap();
        assert!(dir.upload(vec![], bundle).is_err());
        assert!(dir.download(b"missing").is_err());
    }
}
