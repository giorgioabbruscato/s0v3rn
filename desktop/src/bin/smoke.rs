//! FEAT-057 CLI smoke: memory identity round-trip + optional local-node chat.
//!
//! Usage:
//!   cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
//!   SOVEREIGN_NODE_URL=http://127.0.0.1:18443 cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
//!
//! Does not upload to stores or cloud. No PII in stdout (public_id prefix only).

use sovereign_desktop::{chat_smoke, create_and_persist, memory_store, restore};

#[tokio::main]
async fn main() {
    let store = memory_store();
    let (pid, _) = create_and_persist(&store, "1234").expect("create");
    let restored = restore(&store, &pid, "1234").expect("restore");
    assert_eq!(pid, restored);
    println!("OK: identity seal/store/restore (memory stand-in for keychain in CI)");

    let url = chat_smoke::default_node_url();
    match chat_smoke::health(&url).await {
        Ok(true) => {
            let ok = chat_smoke::ciphertext_roundtrip(&url, &[0xee, 0x2e, 0x01, 0x02])
                .await
                .expect("chat");
            println!(
                "OK: chat smoke against {url} → {}",
                if ok { "PASS" } else { "FAIL" }
            );
            if !ok {
                std::process::exit(1);
            }
        }
        _ => {
            println!("SKIP: chat smoke (node not at {url}; start local sovereign-node)");
        }
    }
    println!("OK: FEAT-057 desktop smoke helpers");
}
