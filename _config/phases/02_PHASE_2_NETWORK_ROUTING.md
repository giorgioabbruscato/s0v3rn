# Phase 2: Network Architecture & Routing

## Objective
Anonymous message routing with no metadata leakage.

## Technical Specifications

### 2.1 Network Topology

**Two-Tier Architecture:**

```
Tier 1: Service Node Network (Onion Routing)
  - 3-5 hops per message
  - No single node sees sender + receiver
  - Use case: High-privacy 1:1 chat

Tier 2: Direct Federated (Optional)
  - Direct TLS 1.3 between trusted servers
  - Server knows participants (not content)
  - Use case: Corporate internal, trusted communities
```

### 2.2 Onion Routing Protocol

**Message Journey:**
```
1. Alice's Client
   → Pad message to 4KB
   → Apply 3-layer onion encryption
   → Add cover traffic (if enabled)

2. Entry Node
   → Decrypt layer 1
   → Sees: Alice IP, next hop
   → Batch + jitter (200ms window, 0-300ms random)

3. Middle Node
   → Decrypt layer 2
   → Sees: Previous hop, next hop
   → Batch + jitter

4. Exit Node (Bob's Swarm)
   → Decrypt layer 3
   → Sees: Bob's SovereignID
   → Store encrypted message

5. Bob's Client
   → Poll swarm anonymously
   → Download and decrypt
```

### 2.3 Cover Traffic Modes

| Mode | Frequency | Padding | Battery Impact |
|------|-----------|---------|----------------|
| Maximum Privacy | 24/7 | 4KB fixed | -40% |
| Balanced (Default) | Screen ON + 30min | 1-4KB dynamic | -15% |
| Power Savings | Charging only | 512B-1KB | -5% |

**Technical Details:**
- Packet size: 4KB (matches max padding)
- Frequency: 1 packet every 30-120 seconds (random)
- TTL: 2-3 hops maximum for dummy packets
- Disable if battery <20%

### 2.4 Message Delivery Tiers

| Tier | Jitter | Batching | Privacy | Use Case |
|------|--------|----------|---------|----------|
| Urgent 🔴 | 0-50ms | None | Reduced | Emergencies |
| Standard 🟡 | 100-300ms | 200ms | High | Default |
| Stealth 🟢 | 500-2000ms | 1000ms | Maximum | High-risk |

### 2.5 Swarm Configuration

```
Nodes per swarm: 7
Reconstruction threshold: 4 nodes
Encoding: Reed-Solomon (7, 4)
Storage overhead: 75%
Rotation: 1 node every 24 hours
```

### 2.6 Node Incentive Model

**Reputation Credits:**
- Earn: Uptime + bandwidth provided
- Burn: Routing priority for own traffic
- Decay: -10%/month if inactive
- Cap: 10,000 credits per node

**Badges:**
- Community Node (1000 hours uptime)
- Trusted Infrastructure (NGO sponsored)
- Founding Node (first 100 nodes)
- Swiss Privacy Certified (FADP compliant)

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| Onion Router | Rust | `core/network/onion.rs` |
| Swarm Manager | Rust | `core/network/swarm.rs` |
| Cover Traffic | Rust + Mobile | `core/network/cover_traffic.rs` |
| Node Client | Rust | `server/node/` |
| DHT Implementation | Rust | `core/network/dht.rs` |

## Acceptance Criteria

- [ ] Message routes through 3+ hops
- [ ] No IP address visible to recipient
- [ ] Cover traffic modes switch correctly
- [ ] Swarm survives 3 node failures
- [ ] Latency <2s for Standard tier

## Dependencies
- Libp2p (optional, for DHT)
- Tokio (async runtime)
- Reed-Solomon erasure coding library
```
