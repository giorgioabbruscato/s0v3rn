//! Node directory and 3-hop route selection (Sprint 3 Task 3.2).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use x25519_dalek::PublicKey;

use crate::NetworkError;
use crate::onion::ONION_HOPS;

/// Minimum reputation score allowed on a selected hop (0..=100).
pub const MIN_REPUTATION: u8 = 40;

/// A relay candidate in the local directory (simulates DHT results).
#[derive(Clone, Debug)]
pub struct RelayNode {
    /// Opaque node identifier.
    pub id: Vec<u8>,
    /// X25519 public key for onion layers.
    pub public_key: PublicKey,
    /// Coarse region tag for geographic diversity (e.g. "eu", "us", "ap").
    pub region: String,
    /// Reputation 0..=100.
    pub reputation: u8,
}

/// Selected 3-hop route.
#[derive(Clone, Debug)]
pub struct Route {
    /// Hops outer → inner.
    pub hops: Vec<RelayNode>,
}

impl Route {
    /// Hop public keys for [`crate::onion::OnionPacket::build`].
    pub fn public_keys(&self) -> Vec<PublicKey> {
        self.hops.iter().map(|h| h.public_key).collect()
    }
}

/// In-memory node directory + route cache (DHT lookup stub).
#[derive(Debug, Default)]
pub struct NodeDirectory {
    nodes: Vec<RelayNode>,
    cache: HashMap<Vec<u8>, (Route, Instant)>,
    cache_ttl: Duration,
}

impl NodeDirectory {
    /// Empty directory with a 5-minute route cache TTL.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            cache: HashMap::new(),
            cache_ttl: Duration::from_secs(300),
        }
    }

    /// Insert or replace a relay by id.
    pub fn upsert(&mut self, node: RelayNode) {
        if let Some(existing) = self.nodes.iter_mut().find(|n| n.id == node.id) {
            *existing = node;
        } else {
            self.nodes.push(node);
        }
    }

    /// Simulate DHT lookup: return nodes whose id hash is close to `key` (sorted by XOR distance on first 8 bytes).
    pub fn dht_lookup(&self, key: &[u8]) -> Vec<RelayNode> {
        let target = hash8(key);
        let mut scored: Vec<_> = self
            .nodes
            .iter()
            .map(|n| {
                let d = hash8(&n.id) ^ target;
                (d, n.clone())
            })
            .collect();
        scored.sort_by_key(|(d, _)| *d);
        scored.into_iter().map(|(_, n)| n).collect()
    }

    /// Select a 3-hop route with geographic diversity and reputation floor.
    ///
    /// Retries with remaining candidates if a build would reuse a region when alternatives exist.
    pub fn select_route(
        &mut self,
        destination: &[u8],
        now: Instant,
    ) -> Result<Route, NetworkError> {
        if destination.is_empty() {
            return Err(NetworkError::InvalidParameter);
        }
        if let Some((route, at)) = self.cache.get(destination) {
            if now.duration_since(*at) <= self.cache_ttl {
                return Ok(route.clone());
            }
        }

        let candidates: Vec<RelayNode> = self
            .dht_lookup(destination)
            .into_iter()
            .filter(|n| n.reputation >= MIN_REPUTATION)
            .collect();
        if candidates.len() < ONION_HOPS {
            return Err(NetworkError::InvalidParameter);
        }

        let route = pick_diverse(&candidates).ok_or(NetworkError::InvalidParameter)?;
        self.cache
            .insert(destination.to_vec(), (route.clone(), now));
        Ok(route)
    }

    /// Drop a failed node and invalidate cache entries that used it.
    pub fn report_failure(&mut self, node_id: &[u8]) {
        self.nodes.retain(|n| n.id != node_id);
        self.cache
            .retain(|_, (route, _)| route.hops.iter().all(|h| h.id != node_id));
    }
}

fn pick_diverse(candidates: &[RelayNode]) -> Option<Route> {
    let mut chosen: Vec<RelayNode> = Vec::new();
    let mut used_regions = std::collections::HashSet::new();
    for node in candidates {
        if chosen.len() == ONION_HOPS {
            break;
        }
        if used_regions.contains(&node.region) {
            continue;
        }
        used_regions.insert(node.region.clone());
        chosen.push(node.clone());
    }
    // If diversity exhausted, fill remaining with next best reputations.
    if chosen.len() < ONION_HOPS {
        for node in candidates {
            if chosen.len() == ONION_HOPS {
                break;
            }
            if chosen.iter().any(|c| c.id == node.id) {
                continue;
            }
            chosen.push(node.clone());
        }
    }
    if chosen.len() == ONION_HOPS {
        Some(Route { hops: chosen })
    } else {
        None
    }
}

fn hash8(bytes: &[u8]) -> u64 {
    let dig = Sha256::digest(bytes);
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&dig[..8]);
    u64::from_be_bytes(arr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::OsRng;
    use x25519_dalek::StaticSecret;

    fn node(id: &str, region: &str, rep: u8) -> RelayNode {
        let sk = StaticSecret::random_from_rng(OsRng);
        RelayNode {
            id: id.as_bytes().to_vec(),
            public_key: PublicKey::from(&sk),
            region: region.to_string(),
            reputation: rep,
        }
    }

    #[test]
    fn selects_three_diverse_hops_under_500ms() {
        let mut dir = NodeDirectory::new();
        for (id, region) in [("a", "eu"), ("b", "us"), ("c", "ap"), ("d", "sa"), ("e", "af")] {
            dir.upsert(node(id, region, 80));
        }
        let start = Instant::now();
        let route = dir.select_route(b"dest-user", Instant::now()).unwrap();
        assert!(start.elapsed() < Duration::from_millis(500));
        assert_eq!(route.hops.len(), 3);
        let regions: std::collections::HashSet<_> =
            route.hops.iter().map(|h| h.region.as_str()).collect();
        assert_eq!(regions.len(), 3);
        assert_eq!(route.public_keys().len(), 3);
    }

    #[test]
    fn avoids_low_reputation_and_retries_after_failure() {
        let mut dir = NodeDirectory::new();
        dir.upsert(node("bad", "eu", 10));
        dir.upsert(node("g1", "eu", 90));
        dir.upsert(node("g2", "us", 90));
        dir.upsert(node("g3", "ap", 90));
        dir.upsert(node("g4", "sa", 90));
        let route = dir.select_route(b"x", Instant::now()).unwrap();
        assert!(route.hops.iter().all(|h| h.reputation >= MIN_REPUTATION));
        let victim = route.hops[0].id.clone();
        dir.report_failure(&victim);
        let again = dir.select_route(b"x", Instant::now()).unwrap();
        assert!(again.hops.iter().all(|h| h.id != victim));
    }

    #[test]
    fn cache_returns_same_route_within_ttl() {
        let mut dir = NodeDirectory::new();
        for (id, region) in [("a", "eu"), ("b", "us"), ("c", "ap")] {
            dir.upsert(node(id, region, 80));
        }
        let now = Instant::now();
        let r1 = dir.select_route(b"dest", now).unwrap();
        let r2 = dir.select_route(b"dest", now + Duration::from_secs(1)).unwrap();
        assert_eq!(r1.hops[0].id, r2.hops[0].id);
    }
}
