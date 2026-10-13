//! Sprint 1.5 integration: mnemonic, Shamir+guardian+vault recovery cascade.

use sovereign_crypto::{CryptoError, Identity, MnemonicLength, RecoveryVault};
use std::time::Duration;

#[test]
fn mnemonic_round_trip_preserves_public_id() {
    let identity = Identity::generate().expect("generate");
    let phrase = identity
        .to_mnemonic(MnemonicLength::Words24)
        .expect("mnemonic");
    let restored = Identity::from_mnemonic(&phrase).expect("restore");
    assert_eq!(identity.public_id(), restored.public_id());
}

#[test]
fn shamir_guardian_vault_recovers_with_three_of_five() {
    let identity = Identity::generate().expect("owner");
    let guardians: Vec<Identity> = (0..5)
        .map(|_| Identity::generate().expect("guardian"))
        .collect();

    let shares = identity.split_shares(5, 3).expect("split");
    assert_eq!(shares.len(), 5);

    let sealed: Vec<_> = shares
        .iter()
        .zip(guardians.iter())
        .map(|(share, g)| Identity::seal_share(share, g.x25519_public()).expect("seal"))
        .collect();

    let opened: Vec<_> = sealed
        .iter()
        .zip(guardians.iter())
        .map(|(s, g)| Identity::open_share(s, g.x25519_secret()).expect("open"))
        .collect();

    assert_eq!(
        Identity::combine_shares(&opened[..2], 3).unwrap_err(),
        CryptoError::ShareRecoveryFailed
    );

    let mut vault = RecoveryVault::new(3, Duration::from_secs(60));
    for share in opened.into_iter().take(3) {
        vault.deposit(share).expect("deposit");
    }
    let recovered = vault.try_recover().expect("recover");
    assert_eq!(identity.public_id(), recovered.public_id());
}
