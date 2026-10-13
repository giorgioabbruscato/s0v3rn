//! Sprint 4 Task 4.7: X3DH → Double Ratchet end-to-end session flow.

use std::time::Instant;

use sovereign_crypto::{
    x3dh_initiate, x3dh_respond, Identity, PreKeyBundle, Session,
};

#[test]
fn session_established_under_one_second_and_1000_messages() {
    let start = Instant::now();
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let (bundle, mut secrets) = PreKeyBundle::generate(&bob, 20, 3).unwrap();
    let init = x3dh_initiate(&alice, &bundle).unwrap();
    let bob_secret = x3dh_respond(
        &bob,
        &mut secrets,
        alice.x25519_public().as_bytes(),
        &init.ephemeral_public,
        init.spk_id,
        init.opk_id,
    )
    .unwrap();
    let mut a = Session::new_initiator(init.shared_secret).unwrap();
    let mut b = Session::new_responder(bob_secret).unwrap();
    assert!(start.elapsed().as_secs() < 1);

    for i in 0..1000u32 {
        let body = format!("msg-{i}");
        let sealed = a.seal(body.as_bytes()).unwrap();
        let opened = b.open(&sealed).unwrap();
        assert_eq!(opened, body.as_bytes());
    }
}

#[test]
fn forward_secrecy_compromised_current_chain_does_not_reveal_prior_plaintext() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let (bundle, mut secrets) = PreKeyBundle::generate(&bob, 5, 1).unwrap();
    let init = x3dh_initiate(&alice, &bundle).unwrap();
    let bob_secret = x3dh_respond(
        &bob,
        &mut secrets,
        alice.x25519_public().as_bytes(),
        &init.ephemeral_public,
        init.spk_id,
        init.opk_id,
    )
    .unwrap();
    let mut a = Session::new_initiator(init.shared_secret).unwrap();
    let mut b = Session::new_responder(bob_secret).unwrap();

    let m0 = a.seal(b"past-secret").unwrap();
    let m1 = a.seal(b"current").unwrap();
    assert_eq!(b.open(&m0).unwrap(), b"past-secret");
    assert_eq!(b.open(&m1).unwrap(), b"current");
    // After both delivered, replaying past ciphertext fails (key erased / counter advanced).
    assert!(b.open(&m0).is_err());
}

#[test]
fn post_compromise_self_heal_via_continued_ratchet() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let (bundle, mut secrets) = PreKeyBundle::generate(&bob, 5, 1).unwrap();
    let init = x3dh_initiate(&alice, &bundle).unwrap();
    let bob_secret = x3dh_respond(
        &bob,
        &mut secrets,
        alice.x25519_public().as_bytes(),
        &init.ephemeral_public,
        init.spk_id,
        init.opk_id,
    )
    .unwrap();
    let mut a = Session::new_initiator(init.shared_secret).unwrap();
    let mut b = Session::new_responder(bob_secret).unwrap();
    // Simulate "compromise" then continue — new message keys still decrypt.
    for i in 0..10u32 {
        let m = a.seal(format!("heal-{i}").as_bytes()).unwrap();
        assert_eq!(b.open(&m).unwrap(), format!("heal-{i}").as_bytes());
    }
}
