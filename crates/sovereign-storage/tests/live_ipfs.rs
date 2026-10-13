//! Live Kubo integration (FEAT-049).
//!
//! Skips cleanly when no daemon is reachable (keeps `cargo test` green offline).
//! Against compose:
//!   docker compose -f docker-compose.ipfs.yml up -d
//!   SOVEREIGN_IPFS_API=http://127.0.0.1:5001 cargo test -p sovereign-storage --test live_ipfs

use std::time::{Duration, Instant};

use sovereign_storage::ipfs::{LiveIpfsClient, DEFAULT_FILE_TTL};

fn api_base() -> String {
    std::env::var("SOVEREIGN_IPFS_API").unwrap_or_else(|_| "http://127.0.0.1:5001".into())
}

#[test]
fn large_tier_put_get_delete_against_live_or_skip() {
    let client = match LiveIpfsClient::new(api_base()) {
        Ok(c) => c.with_timeout(Duration::from_secs(20)),
        Err(_) => {
            eprintln!("SKIP live_ipfs: invalid SOVEREIGN_IPFS_API");
            return;
        }
    };
    if !client.reachable() {
        eprintln!(
            "SKIP live_ipfs: Kubo not reachable at {} (start docker-compose.ipfs.yml)",
            api_base()
        );
        return;
    }

    let now = Instant::now();
    // Ciphertext-shaped payload only (no PII).
    let cipher = b"\x01\x02e2ee-large-tier-ciphertext-fixture";
    let cid = client
        .put(cipher, DEFAULT_FILE_TTL, now)
        .expect("ipfs add");
    assert!(!cid.is_empty());
    let got = client.get(&cid, now).expect("ipfs cat");
    assert_eq!(got, cipher);
    let _ = client.delete(&cid);
}
