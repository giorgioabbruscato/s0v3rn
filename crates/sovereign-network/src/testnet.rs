//! Simulated 10-node test network harness (Sprint 3 Task 3.5).

use std::time::{Duration, Instant};

use rand::rngs::OsRng;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::onion::{peel_bytes, recover_payload, OnionPacket};
use crate::route::{NodeDirectory, RelayNode};
use crate::storage::{SwarmStore, DEFAULT_MESSAGE_TTL};
use crate::swarm::Swarm;
use crate::NetworkError;

/// Number of relays in the default testnet.
pub const TESTNET_NODES: usize = 10;

/// A simulated relay with optional failure flag.
#[derive(Clone)]
pub struct TestNode {
    /// Relay metadata.
    pub relay: RelayNode,
    /// Hop secret for onion peel.
    pub secret: StaticSecret,
    /// When true, node is offline.
    pub failed: bool,
}

/// In-process test network.
pub struct TestNetwork {
    /// All relays.
    pub nodes: Vec<TestNode>,
    /// Route directory.
    pub directory: NodeDirectory,
    /// Swarm blob store.
    pub store: SwarmStore,
}

impl TestNetwork {
    /// Build a 10-node testnet with high reputation across regions.
    pub fn new_ten_nodes() -> Self {
        let regions = ["eu", "us", "ap", "sa", "af", "eu", "us", "ap", "sa", "af"];
        let mut nodes = Vec::with_capacity(TESTNET_NODES);
        let mut directory = NodeDirectory::new();
        for i in 0..TESTNET_NODES {
            let secret = StaticSecret::random_from_rng(OsRng);
            let public_key = PublicKey::from(&secret);
            let relay = RelayNode {
                id: format!("node-{i}").into_bytes(),
                public_key,
                region: regions[i].to_string(),
                reputation: 90,
            };
            directory.upsert(relay.clone());
            nodes.push(TestNode {
                relay,
                secret,
                failed: false,
            });
        }
        Self {
            nodes,
            directory,
            store: SwarmStore::new(),
        }
    }

    /// Mark up to `n` nodes failed (first n).
    pub fn fail_nodes(&mut self, n: usize) {
        for node in self.nodes.iter_mut().take(n) {
            node.failed = true;
            self.directory.report_failure(&node.relay.id);
        }
    }

    /// End-to-end: select route, onion-build, peel through online hops (skipping failed).
    /// Returns (recovered_payload, elapsed).
    pub fn send_onion_e2e(&mut self, payload: &[u8]) -> Result<(Vec<u8>, Duration), NetworkError> {
        let start = Instant::now();
        let route = self.directory.select_route(b"dest", Instant::now())?;
        let pkt = OnionPacket::build(&route.public_keys(), payload)?;
        let mut blob = pkt.as_bytes().to_vec();
        for hop in &route.hops {
            let node = self
                .nodes
                .iter()
                .find(|n| n.relay.id == hop.id)
                .ok_or(NetworkError::InvalidParameter)?;
            if node.failed {
                return Err(NetworkError::DecryptFailed);
            }
            blob = if blob.len() == crate::ONION_PACKET_SIZE {
                OnionPacket::from_bytes(&blob)?.peel(&node.secret)?
            } else {
                peel_bytes(&node.secret, &blob)?
            };
        }
        let out = recover_payload(&blob)?;
        Ok((out, start.elapsed()))
    }

    /// Load: store `count` messages in a recipient swarm; return elapsed.
    pub fn load_store_messages(&mut self, count: usize) -> Result<Duration, NetworkError> {
        let dir_ids: Vec<Vec<u8>> = self.nodes.iter().map(|n| n.relay.id.clone()).collect();
        let swarm = Swarm::for_user_epoch(b"bob", &dir_ids, 1)?;
        let now = Instant::now();
        let start = Instant::now();
        for i in 0..count {
            let id = format!("m-{i}").into_bytes();
            self.store.store(
                id,
                b"bob".to_vec(),
                format!("ciphertext-{i}").into_bytes(),
                &swarm,
                DEFAULT_MESSAGE_TTL,
                now,
            )?;
        }
        Ok(start.elapsed())
    }
}

/// Rough process RSS estimate in bytes (best-effort; macOS via `ps`).
pub fn sample_rss_bytes() -> Option<u64> {
    let pid = std::process::id();
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    let kb: u64 = s.trim().parse().ok()?;
    Some(kb.saturating_mul(1024))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_node_network_e2e_under_two_seconds() {
        let mut net = TestNetwork::new_ten_nodes();
        assert_eq!(net.nodes.len(), 10);
        let (payload, elapsed) = net.send_onion_e2e(b"hello-testnet").unwrap();
        assert_eq!(payload, b"hello-testnet");
        assert!(elapsed < Duration::from_secs(2), "elapsed {elapsed:?}");
    }

    #[test]
    fn survives_three_node_failures_for_alternate_routes() {
        let mut net = TestNetwork::new_ten_nodes();
        // Fail three arbitrary nodes not necessarily on first route
        net.fail_nodes(3);
        // Directory should still have ≥3 good nodes for a new route
        let result = net.send_onion_e2e(b"after-failures");
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn load_test_thousand_messages() {
        let mut net = TestNetwork::new_ten_nodes();
        let elapsed = net.load_store_messages(1000).unwrap();
        assert!(
            elapsed < Duration::from_secs(30),
            "1000 stores took {elapsed:?}"
        );
        let _rss = sample_rss_bytes();
    }
}
