//! X3DH key agreement (Sprint 4 Tasks 4.2–4.3).

use hkdf::Hkdf;
use rand::rngs::OsRng;
use sha2::Sha512;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use crate::identity::Identity;
use crate::prekey::{PreKeyBundle, PreKeySecrets, SignedPreKey};
use crate::CryptoError;

/// Result of an X3DH initiation (Alice).
#[derive(Clone)]
pub struct X3DHInitiation {
    /// 32-byte shared secret (root for Double Ratchet).
    pub shared_secret: [u8; 32],
    /// Alice ephemeral public key (sent to Bob).
    pub ephemeral_public: [u8; 32],
    /// Used SPK id.
    pub spk_id: u32,
    /// Used OPK id if any.
    pub opk_id: Option<u32>,
}

impl Drop for X3DHInitiation {
    fn drop(&mut self) {
        self.shared_secret.zeroize();
    }
}

/// Initiate X3DH toward Bob's published bundle.
pub fn initiate(alice: &Identity, bob_bundle: &PreKeyBundle) -> Result<X3DHInitiation, CryptoError> {
    bob_bundle.verify_signatures()?;
    let spk = bob_bundle
        .signed_pre_keys
        .first()
        .ok_or(CryptoError::InvalidParameter)?;
    let (opk_id, opk_public) = match bob_bundle.one_time_keys.first() {
        Some(opk) => (Some(opk.id), Some(opk.public)),
        None => (None, None),
    };
    let ek = StaticSecret::random_from_rng(OsRng);
    let ek_pub = PublicKey::from(&ek);
    let secret = x3dh_secret(
        alice.x25519_secret(),
        &ek,
        &PublicKey::from(bob_bundle.identity_x25519),
        &PublicKey::from(spk.public),
        opk_public.map(PublicKey::from).as_ref(),
    )?;
    Ok(X3DHInitiation {
        shared_secret: secret,
        ephemeral_public: *ek_pub.as_bytes(),
        spk_id: spk.id,
        opk_id,
    })
}

/// Bob responds to Alice's initiation using local secrets.
pub fn respond(
    bob: &Identity,
    secrets: &mut PreKeySecrets,
    alice_identity_x25519: &[u8; 32],
    alice_ephemeral: &[u8; 32],
    spk_id: u32,
    opk_id: Option<u32>,
) -> Result<[u8; 32], CryptoError> {
    let spk = secrets
        .spk(spk_id)
        .ok_or(CryptoError::InvalidParameter)?
        .clone();
    let opk = match opk_id {
        Some(id) => Some(secrets.take_opk(id).ok_or(CryptoError::InvalidParameter)?),
        None => None,
    };
    let secret = x3dh_secret_bob(
        bob.x25519_secret(),
        &spk,
        opk.as_ref(),
        &PublicKey::from(*alice_identity_x25519),
        &PublicKey::from(*alice_ephemeral),
    )?;
    Ok(secret)
}

/// Detect MITM: SPK signature must verify under claimed IK.
pub fn reject_mitm(bundle: &PreKeyBundle, forged_spk: &SignedPreKey) -> Result<(), CryptoError> {
    // Forged SPK under the same IK should fail signature check.
    Identity::verify_with_verifying_key(&bundle.identity_key, &forged_spk.public, &forged_spk.signature)
}

fn x3dh_secret(
    ika: &StaticSecret,
    eka: &StaticSecret,
    ikb: &PublicKey,
    spkb: &PublicKey,
    opkb: Option<&PublicKey>,
) -> Result<[u8; 32], CryptoError> {
    // DH1 = DH(IKa, SPKb), DH2 = DH(EKa, IKb), DH3 = DH(EKa, SPKb), DH4 = DH(EKa, OPKb)?
    let mut dh1 = ika.diffie_hellman(spkb).to_bytes();
    let mut dh2 = eka.diffie_hellman(ikb).to_bytes();
    let mut dh3 = eka.diffie_hellman(spkb).to_bytes();
    let mut ikm = Vec::with_capacity(128);
    ikm.extend_from_slice(&dh1);
    ikm.extend_from_slice(&dh2);
    ikm.extend_from_slice(&dh3);
    if let Some(opk) = opkb {
        let mut dh4 = eka.diffie_hellman(opk).to_bytes();
        ikm.extend_from_slice(&dh4);
        dh4.zeroize();
    }
    dh1.zeroize();
    dh2.zeroize();
    dh3.zeroize();
    let out = hkdf_root(&ikm)?;
    ikm.zeroize();
    Ok(out)
}

fn x3dh_secret_bob(
    ikb: &StaticSecret,
    spkb: &StaticSecret,
    opkb: Option<&StaticSecret>,
    ika: &PublicKey,
    eka: &PublicKey,
) -> Result<[u8; 32], CryptoError> {
    let mut dh1 = spkb.diffie_hellman(ika).to_bytes();
    let mut dh2 = ikb.diffie_hellman(eka).to_bytes();
    let mut dh3 = spkb.diffie_hellman(eka).to_bytes();
    let mut ikm = Vec::with_capacity(128);
    ikm.extend_from_slice(&dh1);
    ikm.extend_from_slice(&dh2);
    ikm.extend_from_slice(&dh3);
    if let Some(opk) = opkb {
        let mut dh4 = opk.diffie_hellman(eka).to_bytes();
        ikm.extend_from_slice(&dh4);
        dh4.zeroize();
    }
    dh1.zeroize();
    dh2.zeroize();
    dh3.zeroize();
    let out = hkdf_root(&ikm)?;
    ikm.zeroize();
    Ok(out)
}

fn hkdf_root(ikm: &[u8]) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha512>::new(Some(b"SovereignChat_X3DH_v1"), ikm);
    let mut out = [0u8; 32];
    hk.expand(b"root", &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prekey::PreKeyBundle;
    use std::time::Instant;

    #[test]
    fn x3dh_shared_secret_matches() {
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let (bundle, mut secrets) = PreKeyBundle::generate(&bob, 10, 1).unwrap();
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
        assert_eq!(init.shared_secret, bob_secret);
        // OPK consumed once
        if let Some(id) = init.opk_id {
            assert!(secrets.take_opk(id).is_none());
        }
    }

    #[test]
    fn mitm_forged_spk_rejected() {
        let bob = Identity::generate().unwrap();
        let (bundle, _) = PreKeyBundle::generate(&bob, 1, 1).unwrap();
        let mut forged = bundle.signed_pre_keys[0].clone();
        forged.public[0] ^= 0xff;
        assert!(reject_mitm(&bundle, &forged).is_err());
        let start = Instant::now();
        bundle.verify_signatures().unwrap();
        assert!(start.elapsed().as_millis() < 500);
    }

    #[test]
    fn fallback_without_opk() {
        let alice = Identity::generate().unwrap();
        let bob = Identity::generate().unwrap();
        let (mut bundle, mut secrets) = PreKeyBundle::generate(&bob, 1, 1).unwrap();
        // Exhaust OPKs
        let id = bundle.one_time_keys[0].id;
        let _ = secrets.take_opk(id);
        bundle.one_time_keys.clear();
        let init = initiate(&alice, &bundle).unwrap();
        assert!(init.opk_id.is_none());
        let bob_secret = respond(
            &bob,
            &mut secrets,
            alice.x25519_public().as_bytes(),
            &init.ephemeral_public,
            init.spk_id,
            None,
        )
        .unwrap();
        assert_eq!(init.shared_secret, bob_secret);
    }
}
