//! Fixed-size 3-hop onion packets (Sprint 3 Task 3.1).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use crate::NetworkError;

/// Wire size of an onion packet (bytes).
pub const ONION_PACKET_SIZE: usize = 4096;
/// Number of hops in v1 onion routes.
pub const ONION_HOPS: usize = 3;

const EPHEMERAL_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const LAYER_OVERHEAD: usize = EPHEMERAL_LEN + NONCE_LEN + 16; // + AES-GCM tag

/// A sealed onion packet of exactly [`ONION_PACKET_SIZE`] bytes.
///
/// # Examples
///
/// ```
/// use x25519_dalek::{PublicKey, StaticSecret};
/// use rand::rngs::OsRng;
/// use sovereign_network::onion::OnionPacket;
///
/// let hops: Vec<StaticSecret> = (0..3).map(|_| StaticSecret::random_from_rng(OsRng)).collect();
/// let pks: Vec<PublicKey> = hops.iter().map(PublicKey::from).collect();
/// let pkt = OnionPacket::build(&pks, b"secret-message").unwrap();
/// assert_eq!(pkt.size(), 4096);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnionPacket {
    bytes: [u8; ONION_PACKET_SIZE],
}

impl OnionPacket {
    /// Packet length (always 4096).
    pub fn size(&self) -> usize {
        ONION_PACKET_SIZE
    }

    /// Borrow raw bytes for the wire.
    pub fn as_bytes(&self) -> &[u8; ONION_PACKET_SIZE] {
        &self.bytes
    }

    /// Parse a wire buffer.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, NetworkError> {
        if bytes.len() != ONION_PACKET_SIZE {
            return Err(NetworkError::InvalidParameter);
        }
        let mut arr = [0u8; ONION_PACKET_SIZE];
        arr.copy_from_slice(bytes);
        Ok(Self { bytes: arr })
    }

    /// Build a 3-layer onion around `payload` for the given hop public keys (outer → inner).
    pub fn build(route: &[PublicKey], payload: &[u8]) -> Result<Self, NetworkError> {
        if route.len() != ONION_HOPS {
            return Err(NetworkError::InvalidParameter);
        }
        // Innermost body: u16 BE length || payload || zero padding
        let max_inner = ONION_PACKET_SIZE - ONION_HOPS * LAYER_OVERHEAD;
        if payload.len() + 2 > max_inner {
            return Err(NetworkError::InvalidParameter);
        }
        let mut body = vec![0u8; max_inner];
        let len = payload.len() as u16;
        body[0..2].copy_from_slice(&len.to_be_bytes());
        body[2..2 + payload.len()].copy_from_slice(payload);

        // Wrap from innermost hop (index 2) to outermost (index 0).
        for hop_pk in route.iter().rev() {
            body = seal_layer(hop_pk, &body)?;
        }
        if body.len() != ONION_PACKET_SIZE {
            return Err(NetworkError::InvalidParameter);
        }
        let mut bytes = [0u8; ONION_PACKET_SIZE];
        bytes.copy_from_slice(&body);
        Ok(Self { bytes })
    }

    /// Peel the outermost layer with the hop’s static secret.
    ///
    /// Returns the next inner blob (still encrypted for later hops, or the final body).
    pub fn peel(&self, hop_secret: &StaticSecret) -> Result<Vec<u8>, NetworkError> {
        peel_bytes(hop_secret, &self.bytes)
    }
}

/// Peel one onion layer from an arbitrary-length sealed blob.
pub fn peel_bytes(hop_secret: &StaticSecret, packet: &[u8]) -> Result<Vec<u8>, NetworkError> {
    open_layer(hop_secret, packet)
}

/// Recover payload after three successful peels (body = len||payload||pad).
pub fn recover_payload(inner_body: &[u8]) -> Result<Vec<u8>, NetworkError> {
    if inner_body.len() < 2 {
        return Err(NetworkError::InvalidParameter);
    }
    let len = u16::from_be_bytes([inner_body[0], inner_body[1]]) as usize;
    if 2 + len > inner_body.len() {
        return Err(NetworkError::InvalidParameter);
    }
    Ok(inner_body[2..2 + len].to_vec())
}

fn seal_layer(recipient_pk: &PublicKey, plaintext: &[u8]) -> Result<Vec<u8>, NetworkError> {
    let ephemeral = StaticSecret::random_from_rng(OsRng);
    let ephemeral_pk = PublicKey::from(&ephemeral);
    let mut shared = ephemeral.diffie_hellman(recipient_pk).to_bytes();
    let key = derive_layer_key(&shared)?;
    shared.zeroize();
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| NetworkError::InvalidParameter)?;
    let mut nonce = [0u8; NONCE_LEN];
    OsRng
        .try_fill_bytes(&mut nonce)
        .map_err(|_| NetworkError::RngUnavailable)?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext)
        .map_err(|_| NetworkError::DecryptFailed)?;
    let mut out = Vec::with_capacity(EPHEMERAL_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(ephemeral_pk.as_bytes());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

fn open_layer(hop_secret: &StaticSecret, packet: &[u8]) -> Result<Vec<u8>, NetworkError> {
    if packet.len() < EPHEMERAL_LEN + NONCE_LEN + 16 {
        return Err(NetworkError::InvalidParameter);
    }
    let mut eph_bytes = [0u8; 32];
    eph_bytes.copy_from_slice(&packet[..32]);
    let ephemeral_pk = PublicKey::from(eph_bytes);
    let nonce = &packet[32..44];
    let ciphertext = &packet[44..];
    let mut shared = hop_secret.diffie_hellman(&ephemeral_pk).to_bytes();
    let key = derive_layer_key(&shared)?;
    shared.zeroize();
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| NetworkError::InvalidParameter)?;
    cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|_| NetworkError::DecryptFailed)
}

fn derive_layer_key(shared: &[u8; 32]) -> Result<[u8; 32], NetworkError> {
    let hk = Hkdf::<Sha256>::new(None, shared);
    let mut out = [0u8; 32];
    hk.expand(b"SovereignChat onion-v1", &mut out)
        .map_err(|_| NetworkError::InvalidParameter)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hop_keys() -> (Vec<StaticSecret>, Vec<PublicKey>) {
        let secrets: Vec<StaticSecret> = (0..ONION_HOPS)
            .map(|_| StaticSecret::random_from_rng(OsRng))
            .collect();
        let pks = secrets.iter().map(PublicKey::from).collect();
        (secrets, pks)
    }

    #[test]
    fn build_is_exactly_4kb_and_round_trips() {
        let (secrets, pks) = hop_keys();
        let payload = b"hello onion world";
        let pkt = OnionPacket::build(&pks, payload).unwrap();
        assert_eq!(pkt.size(), 4096);
        assert_eq!(pkt.as_bytes().len(), 4096);

        let mut blob = pkt.peel(&secrets[0]).unwrap();
        blob = peel_bytes(&secrets[1], &blob).unwrap();
        blob = peel_bytes(&secrets[2], &blob).unwrap();
        let recovered = recover_payload(&blob).unwrap();
        assert_eq!(recovered, payload);
    }

    #[test]
    fn wrong_hop_secret_fails() {
        let (secrets, pks) = hop_keys();
        let pkt = OnionPacket::build(&pks, b"x").unwrap();
        let wrong = StaticSecret::random_from_rng(OsRng);
        assert_eq!(pkt.peel(&wrong), Err(NetworkError::DecryptFailed));
        // Correct first hop still works
        assert!(pkt.peel(&secrets[0]).is_ok());
    }

    #[test]
    fn rejects_bad_route_length_and_oversized_payload() {
        let (_, pks) = hop_keys();
        assert!(OnionPacket::build(&pks[..2], b"x").is_err());
        let huge = vec![0u8; 5000];
        assert!(OnionPacket::build(&pks, &huge).is_err());
        assert!(OnionPacket::from_bytes(&[0u8; 10]).is_err());
    }
}
