//! FEAT-057 / FEAT-076 CLI smoke: identity + Wave A shell + optional local-node chat.
//!
//! Usage:
//!   cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
//!   SOVEREIGN_NODE_URL=http://127.0.0.1:18443 cargo run -p sovereign-desktop --bin sovereign-desktop-smoke
//!
//! Does not upload to stores or cloud. No PII in stdout (public_id prefix only).
//! Headless path (no WebKit). GUI: `cd desktop && npx tauri build` (FEAT-069).

use sovereign_desktop::wave_a::{self, DeliveryStatus, Screen, Shell};
use sovereign_desktop::{chat_smoke, create_and_persist, memory_store, restore};

#[tokio::main]
async fn main() {
    let store = memory_store();
    let (pid, _) = create_and_persist(&store, "1234").expect("create");
    let restored = restore(&store, &pid, "1234").expect("restore");
    assert_eq!(pid, restored);
    println!("OK: identity seal/store/restore (memory stand-in for keychain in CI)");

    // FEAT-076 Wave A shell (list / thread / settings) — Rust source of truth.
    let mut shell = Shell::new(&pid);
    let cid = shell.add_contact("Sov_smoke_peer").expect("invite");
    shell.ensure_local_session(&cid).expect("session");
    shell.open_thread(&cid).expect("open");
    assert_eq!(shell.screen(), Screen::Thread);
    let sent = shell.send_text("wave-a").expect("send");
    assert_eq!(sent.status, DeliveryStatus::Sent);
    assert!(sent.ciphertext.starts_with(sovereign_crypto::RATCHET_WIRE_MAGIC));
    shell.show_settings();
    shell
        .set_node_url("http://127.0.0.1:8443", false)
        .expect("node url");
    let html = shell.render_html_snapshot();
    assert!(html.contains(r#"data-testid="conversation-list""#));
    assert!(html.contains(r#"data-testid="thread-screen""#));
    assert!(html.contains(r#"data-testid="node-settings""#));
    assert!(wave_a::wake_only_payload_ok(&["type", "device_hint"]));
    assert!(!wave_a::wake_only_payload_ok(&["body"]));
    println!("OK: FEAT-076 Wave A shell (list/thread/settings HTML snapshot)");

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
    println!("OK: desktop smoke (FEAT-057 + FEAT-076 + FEAT-069 headless); GUI via src-tauri");
}
