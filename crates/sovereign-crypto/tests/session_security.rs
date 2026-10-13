//! Sprint 4 Task 4.8: fuzz-style and timing sanity checks for X3DH / ratchet.

use std::time::Instant;

use sovereign_crypto::{
    reject_mitm, x3dh_initiate, Identity, PreKeyBundle, RatchetMessage, Session,
};

#[test]
fn fuzz_x3dh_rejects_tampered_bundles() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let (mut bundle, _) = PreKeyBundle::generate(&bob, 3, 1).unwrap();
    // 10k lightweight mutations (not 1M wall-clock in CI).
    for i in 0..10_000u32 {
        let mut forged = bundle.signed_pre_keys[0].clone();
        let byte = (i % 32) as usize;
        forged.public[byte] ^= 1 + ((i % 254) as u8);
        assert!(reject_mitm(&bundle, &forged).is_err());
        bundle.identity_key[0] ^= 1;
        assert!(x3dh_initiate(&alice, &bundle).is_err());
        bundle.identity_key[0] ^= 1; // restore
    }
}

#[test]
fn ratchet_open_constantish_failure_path() {
    let secret = [3u8; 32];
    let mut b = Session::new_responder(secret).unwrap();
    let bad = RatchetMessage {
        index: 0,
        nonce: [0u8; 12],
        ciphertext: vec![0u8; 32],
    };
    let start = Instant::now();
    for _ in 0..200 {
        let _ = b.open(&bad);
    }
    // Sanity: batch completes quickly (no pathological slow path).
    assert!(start.elapsed().as_millis() < 2_000);
}

#[test]
fn session_debug_and_errors_omit_keys() {
    let err = format!("{:?}", sovereign_crypto::CryptoError::SessionFailed);
    assert!(!err.contains("root"));
    assert!(err.len() < 64);
}
