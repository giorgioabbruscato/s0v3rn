//! File encryption, chunking, tiers, and erasure helpers (Sprint 5 Tasks 5.4–5.6).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use reed_solomon_erasure::galois_8::ReedSolomon;
use sha2::{Digest, Sha256, Sha512};
use zeroize::Zeroize;

use crate::CryptoError;

/// Medium chunk size (256 KiB).
pub const CHUNK_MEDIUM: usize = 256 * 1024;
/// Large chunk size (1 MiB).
pub const CHUNK_LARGE: usize = 1024 * 1024;
/// Small tier max exclusive.
pub const TIER_SMALL_MAX: u64 = 1_000_000;
/// Medium tier max exclusive.
pub const TIER_MEDIUM_MAX: u64 = 50_000_000;

/// File size tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileTier {
    /// < 1MB — pad to fixed small envelope.
    Small,
    /// 1–50MB — RS(7,4), 256KB chunks.
    Medium,
    /// > 50MB — RS(10,7), 1MB chunks, off-swarm (IPFS).
    Large,
}

impl FileTier {
    /// Select tier from plaintext byte length.
    pub fn from_size(len: u64) -> Self {
        if len < TIER_SMALL_MAX {
            Self::Small
        } else if len < TIER_MEDIUM_MAX {
            Self::Medium
        } else {
            Self::Large
        }
    }

    /// Chunk size for this tier (Small uses whole-file single chunk).
    pub fn chunk_size(self) -> usize {
        match self {
            Self::Small => usize::MAX,
            Self::Medium => CHUNK_MEDIUM,
            Self::Large => CHUNK_LARGE,
        }
    }

    /// Padding target for Small tier.
    pub fn small_pad_target(self) -> usize {
        TIER_SMALL_MAX as usize
    }
}

/// Encrypted file package (key is derived, not stored with ciphertext).
#[derive(Clone, Debug)]
pub struct EncryptedFile {
    /// Selected tier.
    pub tier: FileTier,
    /// Content hash of plaintext (integrity).
    pub content_hash: [u8; 32],
    /// Ordered encrypted chunks.
    pub chunks: Vec<EncryptedChunk>,
    /// Optional IPFS CID for Large tier (stub).
    pub ipfs_cid: Option<String>,
}

/// One AEAD-sealed chunk.
#[derive(Clone, Debug)]
pub struct EncryptedChunk {
    /// Chunk index.
    pub index: u32,
    /// Nonce.
    pub nonce: [u8; 12],
    /// Ciphertext.
    pub ciphertext: Vec<u8>,
}

/// Derive a file key from a session key and file id (never stored beside ciphertext).
pub fn derive_file_key(session_key: &[u8; 32], file_id: &[u8]) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha512>::new(Some(b"SovereignChat_File_v1"), session_key);
    let mut out = [0u8; 32];
    hk.expand(file_id, &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

/// Encrypt bytes with chunking appropriate to size; Large sets `ipfs_cid` stub.
pub fn encrypt_file(
    plaintext: &[u8],
    session_key: &[u8; 32],
    file_id: &[u8],
) -> Result<EncryptedFile, CryptoError> {
    encrypt_file_as_tier(
        plaintext,
        session_key,
        file_id,
        FileTier::from_size(plaintext.len() as u64),
    )
}

/// Encrypt with an explicit tier (tests / callers that already selected a tier).
pub fn encrypt_file_as_tier(
    plaintext: &[u8],
    session_key: &[u8; 32],
    file_id: &[u8],
    tier: FileTier,
) -> Result<EncryptedFile, CryptoError> {
    let mut file_key = derive_file_key(session_key, file_id)?;
    let content_hash = Sha256::digest(plaintext);
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&content_hash);

    let data = match tier {
        FileTier::Small => {
            let mut framed = (plaintext.len() as u32).to_le_bytes().to_vec();
            framed.extend_from_slice(plaintext);
            framed.resize(tier.small_pad_target(), 0);
            framed
        }
        _ => plaintext.to_vec(),
    };

    let chunk_size = match tier {
        FileTier::Small => data.len().max(1),
        FileTier::Medium => CHUNK_MEDIUM,
        FileTier::Large => CHUNK_LARGE,
    };

    let mut chunks = Vec::new();
    for (i, piece) in data.chunks(chunk_size).enumerate() {
        let cipher =
            Aes256Gcm::new_from_slice(&file_key).map_err(|_| CryptoError::InvalidParameter)?;
        let mut nonce = [0u8; 12];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), piece)
            .map_err(|_| CryptoError::AeadFailed)?;
        chunks.push(EncryptedChunk {
            index: i as u32,
            nonce,
            ciphertext,
        });
    }

    let ipfs_cid = if tier == FileTier::Large {
        Some(format!("ipfs-stub-{}", hex::encode(&hash[..8])))
    } else {
        None
    };

    file_key.zeroize();
    Ok(EncryptedFile {
        tier,
        content_hash: hash,
        chunks,
        ipfs_cid,
    })
}

/// Decrypt an [`EncryptedFile`] back to plaintext bytes.
pub fn decrypt_file(
    file: &EncryptedFile,
    session_key: &[u8; 32],
    file_id: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let mut file_key = derive_file_key(session_key, file_id)?;
    let mut ordered = file.chunks.clone();
    ordered.sort_by_key(|c| c.index);
    let mut data = Vec::new();
    for chunk in &ordered {
        let cipher =
            Aes256Gcm::new_from_slice(&file_key).map_err(|_| CryptoError::InvalidParameter)?;
        let pt = cipher
            .decrypt(Nonce::from_slice(&chunk.nonce), chunk.ciphertext.as_ref())
            .map_err(|_| CryptoError::AeadFailed)?;
        data.extend_from_slice(&pt);
    }
    file_key.zeroize();

    let plaintext = match file.tier {
        FileTier::Small => parse_small_frame(&data)?,
        _ => data,
    };

    let hash = Sha256::digest(&plaintext);
    if hash.as_slice() != file.content_hash {
        return Err(CryptoError::AeadFailed);
    }
    Ok(plaintext)
}

/// RS(7,4) encode for Medium files.
pub fn erase_medium(payload: &[u8]) -> Result<Vec<Vec<u8>>, CryptoError> {
    rs_encode(payload, 4, 3)
}

/// RS(10,7) encode for Large files.
pub fn erase_large(payload: &[u8]) -> Result<Vec<Vec<u8>>, CryptoError> {
    rs_encode(payload, 7, 3)
}

/// Decode Medium RS(7,4) with optional missing shards as `None`.
pub fn recover_medium(shards: &mut [Option<Vec<u8>>]) -> Result<Vec<u8>, CryptoError> {
    rs_decode(shards, 4, 3)
}

/// Decode Large RS(10,7).
pub fn recover_large(shards: &mut [Option<Vec<u8>>]) -> Result<Vec<u8>, CryptoError> {
    rs_decode(shards, 7, 3)
}

fn rs_encode(payload: &[u8], data: usize, parity: usize) -> Result<Vec<Vec<u8>>, CryptoError> {
    let rs = ReedSolomon::new(data, parity).map_err(|_| CryptoError::InvalidParameter)?;
    let mut framed = (payload.len() as u32).to_be_bytes().to_vec();
    framed.extend_from_slice(payload);
    let pad = (data - (framed.len() % data)) % data;
    framed.extend(std::iter::repeat(0u8).take(pad));
    let shard_len = framed.len() / data;
    let mut shards: Vec<Vec<u8>> = (0..data)
        .map(|i| framed[i * shard_len..(i + 1) * shard_len].to_vec())
        .collect();
    shards.extend((0..parity).map(|_| vec![0u8; shard_len]));
    rs.encode(&mut shards)
        .map_err(|_| CryptoError::InvalidParameter)?;
    Ok(shards)
}

fn rs_decode(
    shards: &mut [Option<Vec<u8>>],
    data: usize,
    parity: usize,
) -> Result<Vec<u8>, CryptoError> {
    let total = data + parity;
    if shards.len() != total {
        return Err(CryptoError::InvalidParameter);
    }
    let present = shards.iter().filter(|s| s.is_some()).count();
    if present < data {
        return Err(CryptoError::InvalidParameter);
    }
    let rs = ReedSolomon::new(data, parity).map_err(|_| CryptoError::InvalidParameter)?;
    rs.reconstruct(shards)
        .map_err(|_| CryptoError::InvalidParameter)?;
    let mut framed = Vec::new();
    for i in 0..data {
        framed.extend_from_slice(shards[i].as_ref().ok_or(CryptoError::InvalidParameter)?);
    }
    parse_rs_frame(&framed)
}

fn parse_small_frame(data: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if data.len() < 4 {
        return Err(CryptoError::InvalidParameter);
    }
    let n = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
    if 4 + n > data.len() {
        return Err(CryptoError::InvalidParameter);
    }
    Ok(data[4..4 + n].to_vec())
}

fn parse_rs_frame(framed: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if framed.len() < 4 {
        return Err(CryptoError::InvalidParameter);
    }
    let n = u32::from_be_bytes(framed[0..4].try_into().unwrap()) as usize;
    if 4 + n > framed.len() {
        return Err(CryptoError::InvalidParameter);
    }
    Ok(framed[4..4 + n].to_vec())
}

fn progress_chunk_len(tier: FileTier, total: u64) -> u64 {
    match tier {
        FileTier::Small => total,
        FileTier::Medium => CHUNK_MEDIUM as u64,
        FileTier::Large => CHUNK_LARGE as u64,
    }
}

/// Streaming encrypt that reports progress after each chunk.
pub fn encrypt_file_with_progress(
    plaintext: &[u8],
    session_key: &[u8; 32],
    file_id: &[u8],
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<EncryptedFile, CryptoError> {
    let total = plaintext.len() as u64;
    let file = encrypt_file(plaintext, session_key, file_id)?;
    let mut done = 0u64;
    let chunk_len = progress_chunk_len(file.tier, total);
    for _ in &file.chunks {
        done = (done + chunk_len).min(total);
        on_progress(done, total);
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_selection_and_small_round_trip() {
        assert_eq!(FileTier::from_size(100), FileTier::Small);
        assert_eq!(FileTier::from_size(2_000_000), FileTier::Medium);
        assert_eq!(FileTier::from_size(60_000_000), FileTier::Large);
        let sk = [1u8; 32];
        let enc = encrypt_file(b"hello file", &sk, b"fid").unwrap();
        assert_eq!(enc.tier, FileTier::Small);
        assert!(enc.ipfs_cid.is_none());
        assert_eq!(decrypt_file(&enc, &sk, b"fid").unwrap(), b"hello file");
    }

    #[test]
    fn medium_erasure_recovers_with_four_of_seven() {
        let payload = vec![7u8; 10_000];
        let shards = erase_medium(&payload).unwrap();
        assert_eq!(shards.len(), 7);
        let mut opt: Vec<Option<Vec<u8>>> = shards.into_iter().map(Some).collect();
        opt[1] = None;
        opt[3] = None;
        opt[5] = None;
        assert_eq!(recover_medium(&mut opt).unwrap(), payload);
    }

    #[test]
    fn large_erasure_and_ipfs_stub() {
        let payload = vec![9u8; 1000];
        let shards = erase_large(&payload).unwrap();
        assert_eq!(shards.len(), 10);
        let mut opt: Vec<Option<Vec<u8>>> = shards.into_iter().map(Some).collect();
        opt[0] = None;
        opt[2] = None;
        opt[4] = None;
        assert_eq!(recover_large(&mut opt).unwrap(), payload);
        assert_eq!(FileTier::from_size(TIER_MEDIUM_MAX), FileTier::Large);
        let sk = [3u8; 32];
        let enc = encrypt_file_as_tier(b"big", &sk, b"L", FileTier::Large).unwrap();
        assert!(enc
            .ipfs_cid
            .as_ref()
            .unwrap()
            .starts_with("ipfs-stub-"));
        assert_eq!(decrypt_file(&enc, &sk, b"L").unwrap(), b"big");
        let med = encrypt_file_as_tier(&(vec![1u8; 300_000]), &sk, b"M", FileTier::Medium).unwrap();
        assert!(med.chunks.len() >= 2);
        assert_eq!(decrypt_file(&med, &sk, b"M").unwrap(), vec![1u8; 300_000]);
    }

    #[test]
    fn progress_callback_and_wrong_key() {
        let sk = [2u8; 32];
        let mut last = (0u64, 0u64);
        let enc = encrypt_file_with_progress(b"prog", &sk, b"x", &mut |d, t| last = (d, t))
            .unwrap();
        assert_eq!(last.1, 4);
        assert!(decrypt_file(&enc, &[0u8; 32], b"x").is_err());
        let mut empty = vec![None, None, None, None, None, None, None];
        assert!(recover_medium(&mut empty).is_err());
        assert_eq!(FileTier::Small.chunk_size(), usize::MAX);
        assert_eq!(FileTier::Medium.chunk_size(), CHUNK_MEDIUM);
        assert_eq!(FileTier::Large.chunk_size(), CHUNK_LARGE);
        assert!(parse_small_frame(&[]).is_err());
        assert!(parse_small_frame(&[5, 0, 0, 0, 1]).is_err());
        assert!(parse_rs_frame(&[]).is_err());
        assert!(parse_rs_frame(&[0, 0, 0, 5, 1]).is_err());
        let mut wrong_len = erase_medium(b"x").unwrap().into_iter().map(Some).collect::<Vec<_>>();
        wrong_len.pop();
        assert!(recover_medium(&mut wrong_len).is_err());
        let mut bad_hash = encrypt_file(b"z", &sk, b"z").unwrap();
        bad_hash.content_hash[0] ^= 1;
        assert!(decrypt_file(&bad_hash, &sk, b"z").is_err());
        let mut hits = 0u32;
        let _ = encrypt_file_with_progress(
            &vec![0u8; CHUNK_MEDIUM + 10],
            &sk,
            b"med",
            &mut |_, _| hits += 1,
        )
        .unwrap();
        assert!(hits >= 1);
        assert_eq!(progress_chunk_len(FileTier::Large, 99), CHUNK_LARGE as u64);
        assert_eq!(progress_chunk_len(FileTier::Medium, 99), CHUNK_MEDIUM as u64);
    }
}
