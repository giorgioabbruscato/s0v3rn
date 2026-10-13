//! In-memory swarm message store with TTL, poll, and ACKs (Sprint 3 Task 3.4).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::swarm::{rs_decode, rs_encode, Swarm, SWARM_SIZE};
use crate::NetworkError;

/// Default message TTL (24h).
pub const DEFAULT_MESSAGE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Opaque message identifier.
pub type MessageId = Vec<u8>;

/// Stored ciphertext blob destined for a recipient swarm.
#[derive(Clone, Debug)]
pub struct StoredMessage {
    /// Message id (opaque).
    pub id: MessageId,
    /// Recipient sovereign id (opaque).
    pub recipient: Vec<u8>,
    /// Ciphertext payload (already E2EE sealed by higher layers).
    pub ciphertext: Vec<u8>,
    /// Absolute expiry instant.
    pub expires_at: Instant,
    /// Whether recipient acknowledged delivery.
    pub acked: bool,
}

/// Per-node shard replica in the simulated swarm.
#[derive(Clone, Debug)]
struct ShardReplica {
    message_id: MessageId,
    shard_index: usize,
    data: Vec<u8>,
    expires_at: Instant,
}

/// In-memory multi-node swarm storage (test / local simulation).
///
/// Real network I/O is out of scope; each “node” is a map key.
#[derive(Debug, Default)]
pub struct SwarmStore {
    /// node_id → shard replicas
    nodes: HashMap<Vec<u8>, Vec<ShardReplica>>,
    /// message metadata
    messages: HashMap<MessageId, StoredMessage>,
    /// Offline queue: recipient → pending message ids
    offline_queue: HashMap<Vec<u8>, Vec<MessageId>>,
}

impl SwarmStore {
    /// Empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Store ciphertext on all 7 swarm nodes as RS shards. Returns message id.
    pub fn store(
        &mut self,
        message_id: MessageId,
        recipient: Vec<u8>,
        ciphertext: Vec<u8>,
        swarm: &Swarm,
        ttl: Duration,
        now: Instant,
    ) -> Result<(), NetworkError> {
        if message_id.is_empty() || recipient.is_empty() || ciphertext.is_empty() {
            return Err(NetworkError::InvalidParameter);
        }
        if swarm.nodes.len() != SWARM_SIZE {
            return Err(NetworkError::InvalidParameter);
        }
        let shards = rs_encode(&ciphertext)?;
        let expires_at = now + ttl;
        for (i, node_id) in swarm.nodes.iter().enumerate() {
            let replica = ShardReplica {
                message_id: message_id.clone(),
                shard_index: i,
                data: shards[i].clone(),
                expires_at,
            };
            self.nodes.entry(node_id.clone()).or_default().push(replica);
        }
        self.messages.insert(
            message_id.clone(),
            StoredMessage {
                id: message_id.clone(),
                recipient: recipient.clone(),
                ciphertext,
                expires_at,
                acked: false,
            },
        );
        self.offline_queue
            .entry(recipient)
            .or_default()
            .push(message_id);
        Ok(())
    }

    /// Purge expired shards and metadata.
    pub fn purge_expired(&mut self, now: Instant) {
        for replicas in self.nodes.values_mut() {
            replicas.retain(|r| r.expires_at > now);
        }
        let expired: Vec<_> = self
            .messages
            .iter()
            .filter(|(_, m)| m.expires_at <= now)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &expired {
            self.messages.remove(id);
            for q in self.offline_queue.values_mut() {
                q.retain(|mid| mid != id);
            }
        }
    }

    /// How many swarm nodes still hold a shard for `message_id` (online simulation).
    pub fn online_shard_count(&self, message_id: &[u8], swarm: &Swarm) -> usize {
        swarm
            .nodes
            .iter()
            .filter(|nid| {
                self.nodes
                    .get(*nid)
                    .map(|reps| reps.iter().any(|r| r.message_id == message_id))
                    .unwrap_or(false)
            })
            .count()
    }

    /// Retrieve ciphertext if ≥4 swarm nodes still have shards.
    pub fn retrieve(
        &self,
        message_id: &[u8],
        swarm: &Swarm,
        now: Instant,
    ) -> Result<Vec<u8>, NetworkError> {
        let meta = self
            .messages
            .get(message_id)
            .ok_or(NetworkError::InvalidParameter)?;
        if meta.expires_at <= now {
            return Err(NetworkError::InvalidParameter);
        }
        let mut slots: Vec<Option<Vec<u8>>> = vec![None; SWARM_SIZE];
        let mut present = 0usize;
        for node_id in &swarm.nodes {
            if let Some(reps) = self.nodes.get(node_id) {
                if let Some(r) = reps
                    .iter()
                    .find(|r| r.message_id == message_id && r.expires_at > now)
                {
                    slots[r.shard_index] = Some(r.data.clone());
                    present += 1;
                }
            }
        }
        if present < 4 {
            return Err(NetworkError::InvalidParameter);
        }
        rs_decode(&mut slots)
    }

    /// Poll pending (unacked, unexpired) message ids for a recipient.
    pub fn poll(&self, recipient: &[u8], now: Instant) -> Vec<MessageId> {
        self.offline_queue
            .get(recipient)
            .map(|ids| {
                ids.iter()
                    .filter(|id| {
                        self.messages
                            .get(*id)
                            .map(|m| !m.acked && m.expires_at > now)
                            .unwrap_or(false)
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Acknowledge delivery; removes from offline queue.
    pub fn ack(&mut self, message_id: &[u8]) -> Result<(), NetworkError> {
        let msg = self
            .messages
            .get_mut(message_id)
            .ok_or(NetworkError::InvalidParameter)?;
        msg.acked = true;
        let recipient = msg.recipient.clone();
        if let Some(q) = self.offline_queue.get_mut(&recipient) {
            q.retain(|id| id.as_slice() != message_id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::swarm::Swarm;

    fn swarm7() -> Swarm {
        let dir: Vec<Vec<u8>> = (0..10u8).map(|i| vec![i]).collect();
        Swarm::for_user_epoch(b"alice", &dir, 1).unwrap()
    }

    #[test]
    fn store_on_seven_retrieve_with_four() {
        let mut store = SwarmStore::new();
        let swarm = swarm7();
        let now = Instant::now();
        store
            .store(
                b"msg1".to_vec(),
                b"bob".to_vec(),
                b"ciphertext-hello".to_vec(),
                &swarm,
                DEFAULT_MESSAGE_TTL,
                now,
            )
            .unwrap();
        assert_eq!(store.online_shard_count(b"msg1", &swarm), 7);

        // Simulate 3 nodes offline by clearing their replicas
        for nid in swarm.nodes.iter().take(3) {
            store.nodes.get_mut(nid).unwrap().clear();
        }
        assert_eq!(store.online_shard_count(b"msg1", &swarm), 4);
        let got = store.retrieve(b"msg1", &swarm, now).unwrap();
        assert_eq!(got, b"ciphertext-hello");
    }

    #[test]
    fn ttl_expiry_auto_deletes() {
        let mut store = SwarmStore::new();
        let swarm = swarm7();
        let now = Instant::now();
        store
            .store(
                b"msg2".to_vec(),
                b"bob".to_vec(),
                b"x".to_vec(),
                &swarm,
                Duration::from_millis(1),
                now,
            )
            .unwrap();
        let later = now + Duration::from_secs(1);
        store.purge_expired(later);
        assert!(store.retrieve(b"msg2", &swarm, later).is_err());
        assert!(store.poll(b"bob", later).is_empty());
    }

    #[test]
    fn poll_and_ack_offline_queue() {
        let mut store = SwarmStore::new();
        let swarm = swarm7();
        let now = Instant::now();
        store
            .store(
                b"m".to_vec(),
                b"bob".to_vec(),
                b"payload".to_vec(),
                &swarm,
                DEFAULT_MESSAGE_TTL,
                now,
            )
            .unwrap();
        let pending = store.poll(b"bob", now);
        assert_eq!(pending, vec![b"m".to_vec()]);
        store.ack(b"m").unwrap();
        assert!(store.poll(b"bob", now).is_empty());
    }

    #[test]
    fn retrieve_fails_with_fewer_than_four_nodes() {
        let mut store = SwarmStore::new();
        let swarm = swarm7();
        let now = Instant::now();
        store
            .store(
                b"msg3".to_vec(),
                b"bob".to_vec(),
                b"data".to_vec(),
                &swarm,
                DEFAULT_MESSAGE_TTL,
                now,
            )
            .unwrap();
        for nid in swarm.nodes.iter().take(4) {
            store.nodes.get_mut(nid).unwrap().clear();
        }
        assert_eq!(store.online_shard_count(b"msg3", &swarm), 3);
        assert!(store.retrieve(b"msg3", &swarm, now).is_err());
    }
}
