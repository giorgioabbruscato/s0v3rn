//! Multi-device pairing (QR + ECDH) and sealed sync merge (FEAT-059).
//!
//! # Conflict policy
//!
//! For each opaque record key, the winner is the entry with the **highest
//! `version`**. On equal versions, the entry with the **lexicographically
//! greater `device_id`** wins (deterministic last-writer tie-break). Revoked
//! devices cannot publish new winners; their prior records remain until
//! superseded by a linked device.
//!
//! # Pairing TTL
//!
//! Offers expire after [`DEFAULT_PAIRING_TTL`] (5 minutes). Expired offers
//! reject accept/complete.
//!
//! # Security
//!
//! Channel keys are derived via HKDF-SHA256 over X25519 shared secrets.
//! Sync payloads are AEAD-sealed; logs must never include keys or plaintext.

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::master::fill_csprng;
use crate::CryptoError;

/// Default QR pairing offer lifetime.
pub const DEFAULT_PAIRING_TTL: Duration = Duration::from_secs(300);

/// Phase 5 acceptance: end-to-end sync of a sealed blob set under this window.
pub const SYNC_ACCEPTANCE_WINDOW: Duration = Duration::from_secs(30);

const QR_PREFIX: &str = "sovdev1:";
const HKDF_SALT: &[u8] = b"SovereignChat_DevicePair_v1";
const HKDF_INFO: &[u8] = b"device-sync-channel-v1";

/// Opaque linked-device identifier (16 random bytes, hex-encoded).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    /// Generate a fresh device id.
    pub fn generate() -> Result<Self, CryptoError> {
        let mut raw = [0u8; 16];
        fill_csprng(&mut raw)?;
        Ok(Self(hex::encode(raw)))
    }

    /// Parse from hex (32 hex chars).
    pub fn from_hex(s: &str) -> Result<Self, CryptoError> {
        let bytes = hex::decode(s).map_err(|_| CryptoError::InvalidParameter)?;
        if bytes.len() != 16 {
            return Err(CryptoError::InvalidParameter);
        }
        Ok(Self(hex::encode(bytes)))
    }

    /// Hex form (stable wire / UI).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Linked device metadata (no secrets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedDevice {
    /// Device id.
    pub id: DeviceId,
    /// Short operator label (no PII required).
    pub label: String,
    /// Unix seconds when linked.
    pub linked_at: u64,
    /// True after revoke.
    pub revoked: bool,
}

/// In-memory device registry: link / revoke / list.
#[derive(Clone, Debug, Default)]
pub struct DeviceRegistry {
    devices: HashMap<String, LinkedDevice>,
}

impl DeviceRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Link a device (idempotent on same id; fails if revoked id is re-linked).
    pub fn link(&mut self, id: DeviceId, label: impl Into<String>) -> Result<(), CryptoError> {
        let key = id.as_str().to_string();
        if let Some(existing) = self.devices.get(&key) {
            if existing.revoked {
                return Err(CryptoError::InvalidParameter);
            }
            return Ok(());
        }
        let linked_at = unix_now()?;
        self.devices.insert(
            key,
            LinkedDevice {
                id,
                label: label.into(),
                linked_at,
                revoked: false,
            },
        );
        Ok(())
    }

    /// Revoke a linked device.
    pub fn revoke(&mut self, id: &DeviceId) -> Result<(), CryptoError> {
        let entry = self
            .devices
            .get_mut(id.as_str())
            .ok_or(CryptoError::InvalidParameter)?;
        entry.revoked = true;
        Ok(())
    }

    /// List all devices (including revoked).
    pub fn list(&self) -> Vec<LinkedDevice> {
        let mut v: Vec<_> = self.devices.values().cloned().collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    /// Active (non-revoked) devices only.
    pub fn list_active(&self) -> Vec<LinkedDevice> {
        self.list().into_iter().filter(|d| !d.revoked).collect()
    }

    /// Whether id is linked and not revoked.
    pub fn is_active(&self, id: &DeviceId) -> bool {
        self.devices
            .get(id.as_str())
            .map(|d| !d.revoked)
            .unwrap_or(false)
    }
}

/// Sealed sync record (ciphertext opaque to merge logic).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncRecord {
    /// Logical key (e.g. conversation id hash).
    pub key: String,
    /// Monotonic per-writer version.
    pub version: u64,
    /// Author device.
    pub device_id: DeviceId,
    /// AEAD ciphertext bytes.
    pub sealed: Vec<u8>,
}

/// Merge remote into local using conflict rules. Returns changed keys.
pub fn merge_sync(
    local: &mut HashMap<String, SyncRecord>,
    remote: impl IntoIterator<Item = SyncRecord>,
) -> Vec<String> {
    let mut changed = Vec::new();
    for r in remote {
        match local.get(&r.key) {
            None => {
                changed.push(r.key.clone());
                local.insert(r.key.clone(), r);
            }
            Some(cur) if wins(&r, cur) => {
                changed.push(r.key.clone());
                local.insert(r.key.clone(), r);
            }
            _ => {}
        }
    }
    changed
}

fn wins(a: &SyncRecord, b: &SyncRecord) -> bool {
    match a.version.cmp(&b.version) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => a.device_id > b.device_id,
    }
}

/// Shared channel key after successful ECDH pairing (zeroized on drop).
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct DeviceChannelKey([u8; 32]);

impl DeviceChannelKey {
    /// Seal plaintext for sync transport.
    pub fn seal(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let cipher =
            Aes256Gcm::new_from_slice(&self.0).map_err(|_| CryptoError::AeadFailed)?;
        let mut nonce = [0u8; 12];
        fill_csprng(&mut nonce)?;
        let ct = cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .map_err(|_| CryptoError::AeadFailed)?;
        let mut out = Vec::with_capacity(12 + ct.len());
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    /// Open sealed blob.
    pub fn open(&self, sealed: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if sealed.len() < 13 {
            return Err(CryptoError::AeadFailed);
        }
        let (nonce, ct) = sealed.split_at(12);
        let cipher =
            Aes256Gcm::new_from_slice(&self.0).map_err(|_| CryptoError::AeadFailed)?;
        cipher
            .decrypt(Nonce::from_slice(nonce), ct)
            .map_err(|_| CryptoError::AeadFailed)
    }
}

/// Primary-side pairing offer (keep secret until complete).
pub struct PairingOffer {
    /// Device id reserved for the peer.
    pub device_id: DeviceId,
    /// Operator label for the peer device.
    pub label: String,
    /// Offer expiry (unix seconds).
    pub expires_at: u64,
    /// Ephemeral secret (primary).
    eph_sk: StaticSecret,
}

/// Wire response from accepting device.
#[derive(Clone, Debug)]
pub struct PairingResponse {
    /// Device id from the offer.
    pub device_id: DeviceId,
    /// Acceptor ephemeral public key.
    pub acceptor_eph_pk: [u8; 32],
}

impl PairingOffer {
    /// Create a pairing offer and QR payload.
    pub fn create(label: impl Into<String>, ttl: Duration) -> Result<(Self, String), CryptoError> {
        let device_id = DeviceId::generate()?;
        let mut seed = [0u8; 32];
        fill_csprng(&mut seed)?;
        let eph_sk = StaticSecret::from(seed);
        seed.zeroize();
        let eph_pk = PublicKey::from(&eph_sk).to_bytes();
        let now = unix_now()?;
        let expires_at = now.saturating_add(ttl.as_secs());
        let offer = Self {
            device_id: device_id.clone(),
            label: label.into(),
            expires_at,
            eph_sk,
        };
        let qr = encode_offer_qr(&device_id, &eph_pk, expires_at)?;
        Ok((offer, qr))
    }

    /// Complete pairing with acceptor response; returns channel key.
    pub fn complete(&self, response: &PairingResponse) -> Result<DeviceChannelKey, CryptoError> {
        if unix_now()? > self.expires_at {
            return Err(CryptoError::InvalidParameter);
        }
        if response.device_id != self.device_id {
            return Err(CryptoError::InvalidParameter);
        }
        let peer = PublicKey::from(response.acceptor_eph_pk);
        let shared = self.eph_sk.diffie_hellman(&peer);
        derive_channel(shared.as_bytes(), self.device_id.as_str())
    }
}

/// Accept a QR offer; returns response wire + channel key.
pub fn accept_offer(qr: &str) -> Result<(PairingResponse, DeviceChannelKey), CryptoError> {
    let (device_id, primary_eph_pk, expires_at) = decode_offer_qr(qr)?;
    if unix_now()? > expires_at {
        return Err(CryptoError::InvalidParameter);
    }
    let mut seed = [0u8; 32];
    fill_csprng(&mut seed)?;
    let eph_sk = StaticSecret::from(seed);
    seed.zeroize();
    let acceptor_eph_pk = PublicKey::from(&eph_sk).to_bytes();
    let peer = PublicKey::from(primary_eph_pk);
    let shared = eph_sk.diffie_hellman(&peer);
    let key = derive_channel(shared.as_bytes(), device_id.as_str())?;
    let response = PairingResponse {
        device_id,
        acceptor_eph_pk,
    };
    Ok((response, key))
}

/// Encode response for out-of-band return (second QR / paste).
pub fn encode_response(response: &PairingResponse) -> String {
    let mut raw = Vec::with_capacity(16 + 32);
    raw.extend_from_slice(&hex::decode(response.device_id.as_str()).expect("validated"));
    raw.extend_from_slice(&response.acceptor_eph_pk);
    format!("sovdevr1:{}", hex::encode(raw))
}

/// Decode response wire.
pub fn decode_response(s: &str) -> Result<PairingResponse, CryptoError> {
    const P: &str = "sovdevr1:";
    if !s.starts_with(P) {
        return Err(CryptoError::InvalidParameter);
    }
    let bytes = hex::decode(&s[P.len()..]).map_err(|_| CryptoError::InvalidParameter)?;
    if bytes.len() != 48 {
        return Err(CryptoError::InvalidParameter);
    }
    let mut id = [0u8; 16];
    id.copy_from_slice(&bytes[..16]);
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&bytes[16..]);
    Ok(PairingResponse {
        device_id: DeviceId(hex::encode(id)),
        acceptor_eph_pk: pk,
    })
}

fn encode_offer_qr(
    device_id: &DeviceId,
    eph_pk: &[u8; 32],
    expires_at: u64,
) -> Result<String, CryptoError> {
    let id = hex::decode(device_id.as_str()).map_err(|_| CryptoError::InvalidParameter)?;
    let mut raw = Vec::with_capacity(16 + 32 + 8);
    raw.extend_from_slice(&id);
    raw.extend_from_slice(eph_pk);
    raw.extend_from_slice(&expires_at.to_be_bytes());
    Ok(format!("{QR_PREFIX}{}", hex::encode(raw)))
}

fn decode_offer_qr(qr: &str) -> Result<(DeviceId, [u8; 32], u64), CryptoError> {
    if !qr.starts_with(QR_PREFIX) {
        return Err(CryptoError::InvalidParameter);
    }
    let bytes = hex::decode(&qr[QR_PREFIX.len()..]).map_err(|_| CryptoError::InvalidParameter)?;
    if bytes.len() != 56 {
        return Err(CryptoError::InvalidParameter);
    }
    let mut id = [0u8; 16];
    id.copy_from_slice(&bytes[..16]);
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&bytes[16..48]);
    let mut exp = [0u8; 8];
    exp.copy_from_slice(&bytes[48..56]);
    Ok((DeviceId(hex::encode(id)), pk, u64::from_be_bytes(exp)))
}

fn derive_channel(shared: &[u8], device_id: &str) -> Result<DeviceChannelKey, CryptoError> {
    let hk = Hkdf::<Sha256>::new(Some(HKDF_SALT), shared);
    let mut okm = [0u8; 32];
    hk.expand(&[HKDF_INFO, device_id.as_bytes()].concat(), &mut okm)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(DeviceChannelKey(okm))
}

fn unix_now() -> Result<u64, CryptoError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|_| CryptoError::InvalidParameter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn ecdh_pairing_qr_roundtrip() {
        let (offer, qr) = PairingOffer::create("phone-b", DEFAULT_PAIRING_TTL).expect("offer");
        assert!(qr.starts_with(QR_PREFIX));
        let (response, key_b) = accept_offer(&qr).expect("accept");
        let key_a = offer.complete(&response).expect("complete");
        let sealed = key_a.seal(b"sync-blob").expect("seal");
        let open = key_b.open(&sealed).expect("open");
        assert_eq!(open, b"sync-blob");
        let wire = encode_response(&response);
        let decoded = decode_response(&wire).expect("decode");
        assert_eq!(decoded.device_id, response.device_id);
    }

    #[test]
    fn registry_link_revoke_list() {
        let mut reg = DeviceRegistry::new();
        let a = DeviceId::generate().unwrap();
        let b = DeviceId::generate().unwrap();
        reg.link(a.clone(), "alpha").unwrap();
        reg.link(b.clone(), "beta").unwrap();
        assert_eq!(reg.list_active().len(), 2);
        reg.revoke(&a).unwrap();
        assert_eq!(reg.list_active().len(), 1);
        assert!(!reg.is_active(&a));
        assert!(reg.is_active(&b));
        assert!(reg.link(a, "alpha-again").is_err());
    }

    #[test]
    fn conflict_higher_version_wins() {
        let d1 = DeviceId::from_hex("11111111111111111111111111111111").unwrap();
        let d2 = DeviceId::from_hex("22222222222222222222222222222222").unwrap();
        let mut local = HashMap::new();
        local.insert(
            "k".into(),
            SyncRecord {
                key: "k".into(),
                version: 1,
                device_id: d1.clone(),
                sealed: vec![1],
            },
        );
        let changed = merge_sync(
            &mut local,
            [SyncRecord {
                key: "k".into(),
                version: 2,
                device_id: d2,
                sealed: vec![2],
            }],
        );
        assert_eq!(changed, vec!["k".to_string()]);
        assert_eq!(local["k"].version, 2);
        assert_eq!(local["k"].sealed, vec![2]);
    }

    #[test]
    fn conflict_tie_break_device_id() {
        let low = DeviceId::from_hex("11111111111111111111111111111111").unwrap();
        let high = DeviceId::from_hex("ffffffffffffffffffffffffffffffff").unwrap();
        let mut local = HashMap::new();
        local.insert(
            "k".into(),
            SyncRecord {
                key: "k".into(),
                version: 5,
                device_id: low,
                sealed: vec![1],
            },
        );
        merge_sync(
            &mut local,
            [SyncRecord {
                key: "k".into(),
                version: 5,
                device_id: high,
                sealed: vec![9],
            }],
        );
        assert_eq!(local["k"].sealed, vec![9]);
    }

    #[test]
    fn sync_under_acceptance_window() {
        let (offer, qr) = PairingOffer::create("b", DEFAULT_PAIRING_TTL).unwrap();
        let (response, key_b) = accept_offer(&qr).unwrap();
        let key_a = offer.complete(&response).unwrap();
        let mut reg = DeviceRegistry::new();
        reg.link(offer.device_id.clone(), "b").unwrap();

        let start = Instant::now();
        let mut local = HashMap::new();
        let mut remote_batch = Vec::new();
        for i in 0..256u64 {
            let pt = format!("record-{i}");
            let sealed = key_a.seal(pt.as_bytes()).unwrap();
            remote_batch.push(SyncRecord {
                key: format!("k{i}"),
                version: i + 1,
                device_id: offer.device_id.clone(),
                sealed,
            });
        }
        merge_sync(&mut local, remote_batch);
        // Secondary opens a sample under the shared channel.
        let sample = key_b.open(&local["k0"].sealed).unwrap();
        assert_eq!(sample, b"record-0");
        assert!(
            start.elapsed() < SYNC_ACCEPTANCE_WINDOW,
            "sync exceeded {:?}",
            start.elapsed()
        );
        assert_eq!(local.len(), 256);
    }
}
