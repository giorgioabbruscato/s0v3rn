# Sprint 3: Onion Routing & Swarm

**Duration:** 4 weeks  
**Phase:** 2 (Network & Routing)  
**Goal:** Working 3-hop onion routing with swarm storage

## Week 1-2: Onion Routing

### Task 3.1: Onion Packet Construction
- [x] Implement 3-layer onion encryption
- [x] Each layer uses X25519 shared secret
- [x] Add padding to fixed 4KB size
- [x] Implement packet serialization
- [x] Write decryption tests for each hop

**Acceptance Criteria:**
```rust
let packet = OnionPacket::build(&route, &message);
assert_eq!(packet.size(), 4096);
// Each node can only decrypt its layer
```

### Task 3.2: Node Selection Algorithm
- [x] Implement DHT lookup for node discovery
- [x] Select nodes by geographic diversity
- [x] Avoid nodes with low reputation
- [x] Cache route for reuse (with rotation)
- [x] Handle node failures gracefully

**Acceptance Criteria:**
- Route selection <500ms
- 95% route success rate
- Automatic retry on failure

## Week 3: Swarm Storage

### Task 3.3: Swarm Management
- [x] Implement swarm assignment (hash-based)
- [x] 7 nodes per swarm
- [x] Reed-Solomon (7, 4) encoding
- [x] Implement node rotation (every 24h)
- [x] Handle node join/leave events

**Acceptance Criteria:**
```rust
let swarm = Swarm::for_user(&sovereign_id);
assert_eq!(swarm.nodes.len(), 7);
// Can reconstruct with any 4 nodes
```

### Task 3.4: Message Storage & Retrieval
- [x] Store encrypted messages in swarm
- [x] Implement polling mechanism for retrieval
- [x] Add TTL tracking (auto-delete)
- [x] Implement delivery acknowledgments
- [x] Handle offline recipients (queue)

**Acceptance Criteria:**
- Message stored on 7 nodes
- Retrieval works with 4+ nodes online
- Auto-delete at TTL expiry

## Week 4: Testing & Optimization

### Task 3.5: Network Testing
- [x] Set up test network (10 nodes)
- [x] Measure end-to-end latency
- [x] Test with node failures (up to 3)
- [x] Load test (1000 concurrent messages)
- [x] Profile memory usage

## Week 4: Testing & Optimization (Continued)

### Task 3.6: Cover Traffic Foundation (Continued)

**Acceptance Criteria:**
- Cover traffic indistinguishable from real traffic
- Battery impact matches specifications (Max: -40%, Balanced: -15%, Power: -5%)
- Automatic disable on low battery (<20%)
- WiFi-only option functional

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Onion Router | `core/network/onion.rs` | Rust |
| DHT Implementation | `core/network/dht.rs` | Rust |
| Swarm Manager | `core/network/swarm.rs` | Rust |
| Message Storage | `core/network/storage.rs` | Rust |
| Cover Traffic | `core/network/cover_traffic.rs` | Rust |
| Tests | `tests/network/` | Rust |
| Test Network | `tests/testnet/` | Docker Compose |

## Definition of Done

- [x] 3-hop routing functional end-to-end
- [x] Swarm survives 3 simultaneous node failures
- [x] Message retrieval works with 4+ nodes available
- [x] Cover traffic modes switch correctly
- [x] Latency <2s for standard tier (p95)
- [x] Code reviewed by security engineer
- [x] Demo: Send message through test network with node failures

## Blockers

- DHT stability in high-churn environments (may need libp2p integration)
- Reed-Solomon performance on mobile devices (optimize with SIMD)

## Dependencies

- Sprint 1-2 completion
- `reed-solomon-erasure` crate
- `libp2p` (optional, for DHT)
- Tokio async runtime
- Test network infrastructure (10+ nodes)
