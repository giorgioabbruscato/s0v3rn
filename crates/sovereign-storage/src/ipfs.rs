//! Minimal IPFS HTTP client stub for Large-file off-swarm storage (Sprint 5 Task 5.6).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::StorageError;

/// Default file TTL (matches message TTL: 24h).
pub const DEFAULT_FILE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// In-memory IPFS stand-in (no network). Real HTTP client can replace this later.
#[derive(Debug, Default)]
pub struct IpfsStub {
    blobs: HashMap<String, (Vec<u8>, Instant)>,
}

impl IpfsStub {
    /// Empty stub.
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `data`, return a deterministic CID-like id. Respects `ttl` from `now`.
    pub fn put(&mut self, data: &[u8], ttl: Duration, now: Instant) -> Result<String, StorageError> {
        if data.is_empty() {
            return Err(StorageError::InvalidParameter);
        }
        let cid = format!("bafy{}", hex::encode(&data[..data.len().min(8)]));
        self.blobs.insert(cid.clone(), (data.to_vec(), now + ttl));
        Ok(cid)
    }

    /// Retrieve by CID if not expired.
    pub fn get(&mut self, cid: &str, now: Instant) -> Result<Vec<u8>, StorageError> {
        self.purge(now);
        self.blobs
            .get(cid)
            .map(|(d, _)| d.clone())
            .ok_or(StorageError::NotFound)
    }

    /// Delete immediately.
    pub fn delete(&mut self, cid: &str) -> Result<(), StorageError> {
        if self.blobs.remove(cid).is_some() {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    fn purge(&mut self, now: Instant) {
        self.blobs.retain(|_, (_, exp)| *exp > now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_get_ttl_delete() {
        let mut ipfs = IpfsStub::new();
        let now = Instant::now();
        let cid = ipfs.put(b"large-file", DEFAULT_FILE_TTL, now).unwrap();
        assert_eq!(ipfs.get(&cid, now).unwrap(), b"large-file");
        assert!(ipfs.get(&cid, now + DEFAULT_FILE_TTL + Duration::from_secs(1)).is_err());
        let cid2 = ipfs.put(b"x", Duration::from_secs(60), now).unwrap();
        ipfs.delete(&cid2).unwrap();
        assert!(ipfs.delete(&cid2).is_err());
        assert!(ipfs.put(b"", Duration::from_secs(1), now).is_err());
    }
}
