//! Encrypted local storage for Double Ratchet session state (Sprint 4 Task 4.4).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;
use zeroize::Zeroize;

use crate::ratchet::Session;
use crate::CryptoError;

/// Magic + version for sealed session blobs.
const MAGIC: &[u8; 4] = b"SCS1";

/// Seal a [`Session`] under a 32-byte device key (AES-256-GCM).
pub fn seal_session(session: &Session, device_key: &[u8; 32]) -> Result<Vec<u8>, CryptoError> {
    let plaintext = session.export_state();
    let cipher = Aes256Gcm::new_from_slice(device_key).map_err(|_| CryptoError::InvalidParameter)?;
    let mut nonce = [0u8; 12];
    OsRng
        .try_fill_bytes(&mut nonce)
        .map_err(|_| CryptoError::RNGUnavailable)?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext.as_ref())
        .map_err(|_| CryptoError::AeadFailed)?;
    let mut out = Vec::with_capacity(4 + 12 + ct.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Open a sealed session blob.
pub fn open_session(sealed: &[u8], device_key: &[u8; 32]) -> Result<Session, CryptoError> {
    if sealed.len() < 4 + 12 + 16 || &sealed[..4] != MAGIC {
        return Err(CryptoError::InvalidParameter);
    }
    let nonce = &sealed[4..16];
    let ct = &sealed[16..];
    let cipher = Aes256Gcm::new_from_slice(device_key).map_err(|_| CryptoError::InvalidParameter)?;
    let mut pt = cipher
        .decrypt(Nonce::from_slice(nonce), ct)
        .map_err(|_| CryptoError::AeadFailed)?;
    let session = Session::import_state(&pt)?;
    pt.zeroize();
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prekey::PreKeyBundle;
    use crate::x3dh::{initiate, respond};
    use crate::Identity;

    #[test]
    fn seal_open_preserves_message_capability() {
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let (bundle, mut secrets) = PreKeyBundle::generate(&bob, 2, 1).unwrap();
        let init = initiate(&alice, &bundle).unwrap();
        let bob_secret = respond(
            &bob,
            &mut secrets,
            alice.x25519_public().as_bytes(),
            &init.ephemeral_public,
            init.spk_id,
            init.opk_id,
        )
        .unwrap();
        let a = Session::new_initiator(init.shared_secret).unwrap();
        let mut b = Session::new_responder(bob_secret).unwrap();
        let key = [9u8; 32];
        let sealed = seal_session(&a, &key).unwrap();
        let mut a2 = open_session(&sealed, &key).unwrap();
        let msg = a2.seal(b"after restore").unwrap();
        assert_eq!(b.open(&msg).unwrap(), b"after restore");
        // Wrong key fails
        assert!(open_session(&sealed, &[0u8; 32]).is_err());
        assert!(open_session(b"bad", &key).is_err());
    }
}
