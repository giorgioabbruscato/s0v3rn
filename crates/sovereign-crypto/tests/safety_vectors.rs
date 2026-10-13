
//! Golden safety-number vectors for Flutter E2E (FEAT-013).

use std::fs;
use std::path::PathBuf;

use sovereign_crypto::{Identity, SafetyNumber};

fn b64url(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let n = (bytes[i] as u32) << 16;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
    }
    out
}

#[test]
fn export_and_validate_golden_vectors() {
    let mut alice_master = [0u8; 32];
    alice_master[0] = 1;
    let mut bob_master = [0u8; 32];
    bob_master[0] = 2;
    let alice = Identity::from_master_entropy(&alice_master).unwrap();
    let bob = Identity::from_master_entropy(&bob_master).unwrap();
    let a = alice.verifying_key_bytes();
    let b = bob.verifying_key_bytes();
    let safety = SafetyNumber::generate(&a, &b).unwrap();
    assert_eq!(SafetyNumber::generate(&b, &a).unwrap(), safety);

    let emoji_json = safety
        .emoji()
        .iter()
        .map(|e| format!("\"{e}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let json = format!(
        "{{\n  \"pair_id\": \"alice-bob-v1\",\n  \"local_vk_b64\": \"{}\",\n  \"peer_vk_b64\": \"{}\",\n  \"emoji\": [{emoji_json}],\n  \"digits\": \"{}\"\n}}\n",
        b64url(&a),
        b64url(&b),
        safety.digits()
    );

    // Write into mobile assets when running from workspace root.
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop();
    path.pop();
    path.push("mobile/assets/safety_vectors.json");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&path, &json).expect("write vectors");
    let loaded = fs::read_to_string(&path).unwrap();
    assert!(loaded.contains(safety.digits()));
    assert!(loaded.contains("alice-bob-v1"));
    eprintln!("wrote {}", path.display());
    eprintln!("{json}");
}
