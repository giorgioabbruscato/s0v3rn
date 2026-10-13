//! Hash-based swarm assignment and Reed-Solomon (7,4) shares (Sprint 3 Task 3.3).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reed_solomon_erasure::galois_8::ReedSolomon;
use sha2::{Digest, Sha256};

use crate::NetworkError;

/// Nodes per user swarm.
pub const SWARM_SIZE: usize = 7;
/// Data shards in RS(7,4).
pub const RS_DATA: usize = 4;
/// Parity shards (SWARM_SIZE - RS_DATA).
pub const RS_PARITY: usize = 3;
/// Rotation period.
pub const ROTATION_PERIOD: Duration = Duration::from_secs(24 * 60 * 60);

/// A swarm assigned to a sovereign id for a rotation epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swarm {
    /// Opaque node ids (exactly [`SWARM_SIZE`]).
    pub nodes: Vec<Vec<u8>>,
    /// Rotation epoch index (floor(unix / 86400) + salt derived).
    pub epoch: u64,
}

impl Swarm {
    /// Assign a 7-node swarm for `sovereign_id` using `directory` node ids and current time.
    pub fn for_user(sovereign_id: &[u8], directory: &[Vec<u8>], now: SystemTime) -> Result<Self, NetworkError> {
        if sovereign_id.is_empty() || directory.len() < SWARM_SIZE {
            return Err(NetworkError::InvalidParameter);
        }
        let epoch = now
            .duration_since(UNIX_EPOCH)
            .map_err(|_| NetworkError::InvalidParameter)?
            .as_secs()
            / ROTATION_PERIOD.as_secs();
        Self::for_user_epoch(sovereign_id, directory, epoch)
    }

    /// Deterministic assignment for a fixed epoch (tests / rotation).
    pub fn for_user_epoch(
        sovereign_id: &[u8],
        directory: &[Vec<u8>],
        epoch: u64,
    ) -> Result<Self, NetworkError> {
        if sovereign_id.is_empty() || directory.len() < SWARM_SIZE {
            return Err(NetworkError::InvalidParameter);
        }
        let mut scored: Vec<(u64, Vec<u8>)> = directory
            .iter()
            .map(|id| {
                let mut h = Sha256::new();
                h.update(sovereign_id);
                h.update(epoch.to_be_bytes());
                h.update(id);
                let dig = h.finalize();
                let mut arr = [0u8; 8];
                arr.copy_from_slice(&dig[..8]);
                (u64::from_be_bytes(arr), id.clone())
            })
            .collect();
        scored.sort_by_key(|(score, _)| *score);
        let nodes: Vec<Vec<u8>> = scored.into_iter().take(SWARM_SIZE).map(|(_, id)| id).collect();
        Ok(Self { nodes, epoch })
    }
}

/// Encode payload into 7 equal-sized shards (4 data + 3 parity). Missing shards use `None` on decode.
pub fn rs_encode(payload: &[u8]) -> Result<Vec<Vec<u8>>, NetworkError> {
    let rs = ReedSolomon::new(RS_DATA, RS_PARITY).map_err(|_| NetworkError::InvalidParameter)?;
    // Pad to multiple of RS_DATA
    // Frame: u32 BE length || payload || zero pad to multiple of RS_DATA
    let mut framed = (payload.len() as u32).to_be_bytes().to_vec();
    framed.extend_from_slice(payload);
    let pad2 = (RS_DATA - (framed.len() % RS_DATA)) % RS_DATA;
    framed.extend(std::iter::repeat(0u8).take(pad2));
    let shard_len = framed.len() / RS_DATA;
    let mut shards: Vec<Vec<u8>> = (0..RS_DATA)
        .map(|i| framed[i * shard_len..(i + 1) * shard_len].to_vec())
        .collect();
    for _ in 0..RS_PARITY {
        shards.push(vec![0u8; shard_len]);
    }
    rs.encode(&mut shards)
        .map_err(|_| NetworkError::InvalidParameter)?;
    Ok(shards)
}

/// Reconstruct payload from any 4+ present shards (`None` = missing).
pub fn rs_decode(shards: &mut [Option<Vec<u8>>]) -> Result<Vec<u8>, NetworkError> {
    if shards.len() != SWARM_SIZE {
        return Err(NetworkError::InvalidParameter);
    }
    let present = shards.iter().filter(|s| s.is_some()).count();
    if present < RS_DATA {
        return Err(NetworkError::InvalidParameter);
    }
    let rs = ReedSolomon::new(RS_DATA, RS_PARITY).map_err(|_| NetworkError::InvalidParameter)?;
    rs.reconstruct(shards)
        .map_err(|_| NetworkError::DecryptFailed)?;
    let mut framed = Vec::new();
    for shard in shards.iter().take(RS_DATA) {
        framed.extend_from_slice(shard.as_ref().ok_or(NetworkError::DecryptFailed)?);
    }
    if framed.len() < 4 {
        return Err(NetworkError::InvalidParameter);
    }
    let len = u32::from_be_bytes([framed[0], framed[1], framed[2], framed[3]]) as usize;
    if 4 + len > framed.len() {
        return Err(NetworkError::InvalidParameter);
    }
    Ok(framed[4..4 + len].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> Vec<Vec<u8>> {
        (0..12u8).map(|i| vec![i]).collect()
    }

    #[test]
    fn swarm_has_seven_nodes_and_rotates() {
        let d = dir();
        let s0 = Swarm::for_user_epoch(b"Sov_user", &d, 0).unwrap();
        let s1 = Swarm::for_user_epoch(b"Sov_user", &d, 1).unwrap();
        assert_eq!(s0.nodes.len(), 7);
        assert_ne!(s0.nodes, s1.nodes);
    }

    #[test]
    fn reed_solomon_recovers_with_four_shards() {
        let shards = rs_encode(b"swarm-payload").unwrap();
        assert_eq!(shards.len(), 7);
        let mut partial: Vec<Option<Vec<u8>>> = shards.into_iter().map(Some).collect();
        // Drop 3 shards
        partial[1] = None;
        partial[3] = None;
        partial[6] = None;
        let out = rs_decode(&mut partial).unwrap();
        assert_eq!(out, b"swarm-payload");
    }
}
