//! Sprint 5 Task 5.8: file sharing end-to-end (sizes + erasure survival).

use sovereign_crypto::{
    decrypt_file, encrypt_file, encrypt_file_as_tier, erase_large, erase_medium, recover_large,
    recover_medium, FileTier,
};

#[test]
fn small_medium_large_encrypt_decrypt() {
    let sk = [5u8; 32];
    let small = encrypt_file(b"tiny", &sk, b"s").unwrap();
    assert_eq!(small.tier, FileTier::Small);
    assert_eq!(decrypt_file(&small, &sk, b"s").unwrap(), b"tiny");

    let med_pt = vec![3u8; 1_500_000];
    let med = encrypt_file(&med_pt, &sk, b"m").unwrap();
    assert_eq!(med.tier, FileTier::Medium);
    assert_eq!(decrypt_file(&med, &sk, b"m").unwrap(), med_pt);

    let large_pt = b"not-really-100mb";
    let large = encrypt_file_as_tier(large_pt, &sk, b"l", FileTier::Large).unwrap();
    assert!(large.ipfs_cid.is_some());
    assert_eq!(decrypt_file(&large, &sk, b"l").unwrap(), large_pt);
}

#[test]
fn erasure_survives_three_node_losses() {
    let payload = vec![42u8; 50_000];
    let shards = erase_medium(&payload).unwrap();
    let mut opt: Vec<_> = shards.into_iter().map(Some).collect();
    opt[0] = None;
    opt[2] = None;
    opt[6] = None;
    assert_eq!(recover_medium(&mut opt).unwrap(), payload);

    let shards = erase_large(&payload).unwrap();
    let mut opt: Vec<_> = shards.into_iter().map(Some).collect();
    opt[1] = None;
    opt[3] = None;
    opt[5] = None;
    assert_eq!(recover_large(&mut opt).unwrap(), payload);
}
