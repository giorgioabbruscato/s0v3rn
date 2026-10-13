//! Sprint 1.5 security: errors and Debug must not leak secret material.

use sovereign_crypto::{CryptoError, Identity, MnemonicLength};

#[test]
fn crypto_error_display_has_no_secret_payloads() {
    let msgs = [
        CryptoError::RNGUnavailable.to_string(),
        CryptoError::PublicIdInvariant.to_string(),
        CryptoError::KdfFailed.to_string(),
        CryptoError::AeadFailed.to_string(),
        CryptoError::InvalidMnemonic.to_string(),
        CryptoError::ShareRecoveryFailed.to_string(),
        CryptoError::VaultUnavailable.to_string(),
        CryptoError::InvalidParameter.to_string(),
        CryptoError::SignatureFailed.to_string(),
        CryptoError::SessionFailed.to_string(),
    ];
    for msg in msgs {
        assert!(!msg.contains("Sov_"), "unexpected id leak: {msg}");
        assert!(!msg.is_empty());
        // Error text is fixed English — never embeds caller secrets.
        assert!(msg.len() < 80, "error too verbose: {msg}");
    }
}

#[test]
fn failed_unseal_and_debug_omit_planted_secrets() {
    let identity = Identity::generate().expect("gen");
    let phrase = identity
        .to_mnemonic(MnemonicLength::Words24)
        .expect("mnemonic");
    let pin = "unique-pin-xyzzy-42";
    let sealed = identity.seal_with_pin(pin).expect("seal");

    let err = Identity::unseal_with_pin(&sealed, "wrong-pin").unwrap_err();
    let err_text = format!("{err:?} | {err}");
    assert!(!err_text.contains(pin), "PIN leaked in error: {err_text}");
    assert!(
        !err_text.contains(&phrase),
        "full mnemonic leaked in error: {err_text}"
    );
    // BIP-39 words can be English substrings of fixed error copy (e.g. "cry" in
    // "encryption"); only fail when a mnemonic word appears as its own token.
    let err_tokens: Vec<&str> = err_text
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|t| !t.is_empty())
        .collect();
    for word in phrase.split_whitespace() {
        assert!(
            !err_tokens.iter().any(|t| t.eq_ignore_ascii_case(word)),
            "mnemonic word {word} leaked as token in error: {err_text}"
        );
    }

    let dbg_identity = format!("{identity:?}");
    assert!(dbg_identity.contains("[redacted]"));
    assert!(!dbg_identity.contains(&phrase));
    for word in phrase.split_whitespace().take(3) {
        // Full phrase must not appear; individual BIP-39 words can collide with
        // English Debug field names only if we stringify secrets — we don't.
        assert!(
            !dbg_identity.contains(&format!("\"{word}\"")),
            "quoted mnemonic word in Debug: {dbg_identity}"
        );
    }

    let shares = identity.split_shares(5, 3).expect("split");
    let share_hex = bytes_to_hex(shares[0].as_bytes());
    let dbg_share = format!("{:?}", shares[0]);
    assert_eq!(dbg_share, "RecoveryShare([redacted])");
    assert!(!dbg_share.contains(&share_hex));
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}
