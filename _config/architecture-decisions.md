# SovereignChat Architecture Decision Record (ADR)

**Document Version:** 1.0  
**Last Updated:** 2026-01-10  
**Status:** Active  
**Owner:** Development Team

---

## Table of Contents

1. [Overall Architecture Style](#1-overall-architecture-style)
2. [Technology Stack](#2-technology-stack)
3. [Data Architecture](#3-data-architecture)
4. [Security Architecture](#4-security-architecture)
5. [Network Architecture](#5-network-architecture)
6. [Client Architecture](#6-client-architecture)
7. [Deployment Architecture](#7-deployment-architecture)
8. [Module Extraction Strategy](#8-module-extraction-strategy)
9. [Code Reuse Strategy](#9-code-reuse-strategy)
10. [Scalability Decisions](#10-scalability-decisions)

---



## 1. Overall Architecture Style



### Decision: Modular Monolith with Extractable Services

**Status:** ✅ Accepted  
**Date:** 2026-01-10

### Context

We need an architecture that:

- Is simple to self-host (single node per operator)
- Has high performance (minimal latency)
- Can be reused in other projects
- Can scale if needed in the future



### Options Considered


| Option                 | Pros                               | Cons                                                      |
| ---------------------- | ---------------------------------- | --------------------------------------------------------- |
| **Pure Microservices** | Independent scaling, team autonomy | High complexity, network overhead, difficult self-hosting |
| **Pure Monolith**      | Simple, fast, easy to debug        | Hard to extract later, tight coupling                     |
| **Modular Monolith**   | Best of both worlds                | Requires discipline in module boundaries                  |




### Decision

We will build a **Modular Monolith** where:

- Each module is a separate Rust crate
- Modules communicate via Trait interfaces (not direct structs)
- Any module can be extracted to a microservice with minimal changes
- Single binary deployment per node



### Consequences

**Positive:**

- ✅ Single Docker container (self-hosting friendly)
- ✅ Local function calls (zero network overhead)
- ✅ ACID transactions (single database)
- ✅ Easy debugging (single stack trace)
- ✅ Modules reusable as crates in other projects

**Negative:**

- ⚠️ Requires discipline to maintain module boundaries
- ⚠️ Cannot scale modules independently (until extracted)
- ⚠️ Binary size grows with all modules included



### Implementation

```
sovereignchat/
├── crates/                    # Reusable libraries
│   ├── sovereign-crypto/
│   ├── sovereign-network/
│   ├── sovereign-protocol/
│   ├── sovereign-storage/
│   └── sovereign-api/
│
├── server/                    # Modular monolith
│   ├── src/
│   │   ├── modules/
│   │   │   ├── messages/
│   │   │   ├── identity/
│   │   │   ├── swarm/
│   │   │   └── recovery/
│   │   ├── api/
│   │   ├── grpc/
│   │   └── main.rs
│   └── Cargo.toml
```

---



## 2. Technology Stack



### 2.1 Backend Language

**Decision:** Rust  
**Status:** ✅ Accepted

**Rationale:**

- Memory safety without garbage collection
- High performance (comparable to C++)
- Strong type system prevents runtime errors
- Excellent crypto library ecosystem
- Cross-platform compilation

**Alternatives Considered:**


| Language    | Why Rejected                          |
| ----------- | ------------------------------------- |
| Go          | GC pauses, less type safety           |
| Python      | Too slow for crypto operations        |
| Java/Kotlin | JVM overhead, larger memory footprint |
| C++         | Memory safety concerns                |




### 2.2 Web Framework

**Decision:** Axum (REST) + Tonic (gRPC)  
**Status:** ✅ Accepted

**Rationale:**

- Axum: Type-safe routing, Tokio-native, excellent ergonomics
- Tonic: Protobuf-based, HTTP/2, streaming support
- Both integrate seamlessly with Tokio async runtime



### 2.3 Database

**Decision:** SQLite + SQLCipher  
**Status:** ✅ Accepted

**Rationale:**

- Single file database (easy backup/restore)
- SQLCipher provides AES-256 encryption at rest
- No external database server required (simplifies deployment)
- Sufficient performance for single-node deployment

**Alternatives Considered:**


| Database   | Why Rejected                                       |
| ---------- | -------------------------------------------------- |
| PostgreSQL | Requires separate server, overkill for single node |
| MongoDB    | No ACID transactions, larger footprint             |
| RocksDB    | No SQL, more complex queries                       |


**Extraction Path:**
If we need to scale storage independently:

```rust
// Today: SQLite implementation
pub struct SqliteStorage { pool: SqlitePool }

// Future: PostgreSQL implementation
pub struct PostgresStorage { pool: PgPool }

// Future: Distributed implementation
pub struct DistributedStorage { nodes: Vec<StorageClient> }

// All implement the same Trait - no code changes needed
#[async_trait]
pub trait Storage: Send + Sync {
    async fn store(&self, data: EncryptedData) -> Result<()>;
    async fn retrieve(&self, id: &str) -> Result<EncryptedData>;
}
```



### 2.4 Async Runtime

**Decision:** Tokio  
**Status:** ✅ Accepted

**Rationale:**

- Industry standard for Rust async
- Excellent performance
- Rich ecosystem (tokio-util, tokio-stream, etc.)
- Multi-threaded runtime for CPU-bound operations

---



## 3. Data Architecture



### 3.1 Database per Node

**Decision:** Single SQLite Database per Node  
**Status:** ✅ Accepted

**Schema:**

```sql
-- Core tables (see 04_PHASE_4_SERVER_DATABASE.md)
users, messages, swarms, nodes, recovery_vaults, spam_reports
```

**Rationale:**

- Simple backup (copy single file)
- ACID transactions across all tables
- No distributed transaction complexity
- SQLCipher encryption for sensitive data



### 3.2 Data Encryption

**Decision:** Encryption at Rest + Encryption in Transit  
**Status:** ✅ Accepted


| Data Type          | At Rest            | In Transit | Notes                   |
| ------------------ | ------------------ | ---------- | ----------------------- |
| Messages           | AES-256-GCM (E2EE) | TLS 1.3    | Server cannot decrypt   |
| Pre-Keys           | Plaintext (public) | TLS 1.3    | Public by design        |
| Recovery Fragments | AES-256-GCM        | TLS 1.3    | Encrypted before upload |
| Node Keys          | OS Keychain        | TLS 1.3    | Never stored in DB      |
| User Profiles      | AES-256-GCM        | TLS 1.3    | Encrypted with user key |




### 3.3 Data Retention

**Decision:** TTL-Based Automatic Deletion  
**Status:** ✅ Accepted


| Data Type       | Default TTL                | Configurable | Legal Basis         |
| --------------- | -------------------------- | ------------ | ------------------- |
| Messages        | 30 days                    | 1h - 1 year  | Consent             |
| Pre-Keys (OTK)  | After use                  | No           | Contract            |
| Pre-Keys (SPK)  | 7 days                     | No           | Contract            |
| Recovery Vaults | 24 hours                   | No           | Consent             |
| Spam Reports    | 90 days                    | No           | Legitimate Interest |
| Node Reputation | Until deregistration + 30d | No           | Contract            |


**Implementation:**

```sql
-- Every table with TTL has expires_at column
CREATE TABLE messages (
    message_id UUID PRIMARY KEY,
    -- ... other columns ...
    expires_at TIMESTAMP NOT NULL,
    INDEX idx_expires (expires_at)
);

-- Hourly cleanup job
DELETE FROM messages WHERE expires_at < NOW();
```

---



## 4. Security Architecture



### 4.1 Key Management

**Decision:** Hierarchical Key Derivation  
**Status:** ✅ Accepted

```
Master Key (Device-Specific)
    ↓ HKDF
Identity Key (Ed25519)
    ↓ HKDF
Session Keys (Double Ratchet)
    ↓ HKDF
Message Keys (AES-256-GCM)
```

**Rationale:**

- Compromise of lower key doesn't affect higher keys
- Automatic key rotation (every message)
- Forward secrecy guaranteed



### 4.2 Authentication

**Decision:** Cryptographic Identity (No Passwords)  
**Status:** ✅ Accepted

**Rationale:**

- No password to forget/steal
- Identity = Private Key (Ed25519)
- Biometric authentication for local key access
- Recovery via Shamir Secret Sharing (not password reset)



### 4.3 Authorization

**Decision:** Capability-Based (Key Ownership)  
**Status:** ✅ Accepted

**Implementation:**

```rust
// To access data, you must prove ownership of the key
fn verify_access(request: &Request, public_key: &PublicKey) -> Result<()> {
    let signature = request.signature.ok_or(Error::Unauthorized)?;
    let message = request.signed_data();
    
    if !public_key.verify(&message, &signature)? {
        return Err(Error::Unauthorized);
    }
    
    Ok(())
}
```



### 4.4 Network Security

**Decision:** TLS 1.3 for All External Communication  
**Status:** ✅ Accepted


| Communication   | Protocol     | Encryption         |
| --------------- | ------------ | ------------------ |
| Client → Server | HTTPS (REST) | TLS 1.3            |
| Node → Node     | gRPC         | TLS 1.3 + mTLS     |
| Onion Routing   | Custom       | Multi-layer X25519 |


**mTLS for Node-to-Node:**

- Mutual authentication (both parties verify certificates)
- Prevents rogue nodes from joining network
- Certificate rotation every 90 days

---



## 5. Network Architecture



### 5.1 Routing Strategy

**Decision:** Onion Routing (3-5 Hops)  
**Status:** ✅ Accepted

**Rationale:**

- No single node sees sender + receiver
- Hides IP addresses from message recipient
- Resistant to traffic analysis (with cover traffic)

**Trade-offs:**

- ✅ Maximum privacy
- ⚠️ Higher latency (2-5s vs 100ms for direct)
- ⚠️ More bandwidth (3-5x for routing layers)



### 5.2 Swarm Configuration

**Decision:** 7 Nodes per Swarm, Reed-Solomon (7, 4)  
**Status:** ✅ Accepted

**Rationale:**

- Tolerates 3 simultaneous node failures
- Any 4 nodes can reconstruct data
- Geographic distribution reduces correlation risk

**Storage Overhead:** 75% (acceptable for resilience)

### 5.3 Node Discovery

**Decision:** Distributed Hash Table (DHT)  
**Status:** ✅ Accepted

**Implementation:**

- Kademlia-based DHT
- Lookup: `Hash(SovereignID) → Swarm Node List`
- Anonymous lookups via onion routing

**Alternatives Considered:**


| Method           | Why Rejected                             |
| ---------------- | ---------------------------------------- |
| Central Registry | Single point of failure, privacy concern |
| DNS-Based        | Caching issues, less flexible            |
| Gossip Protocol  | Slower convergence                       |


---



## 6. Client Architecture



### 6.1 Local-First Design

**Decision:** All Data Stored Locally First  
**Status:** ✅ Accepted

**Rationale:**

- Works offline (no network dependency)
- User controls their data (GDPR compliance)
- Server is cache/relay only (can be deleted anytime)

**Sync Strategy:**

```
User Action → Local DB (immediate) → Background Sync → Server
```



### 6.2 Multi-Platform Strategy

**Decision:** Flutter (Mobile) + Tauri (Desktop) + React (Web)  
**Status:** ✅ Accepted


| Platform    | Framework    | Crypto      | Use Case         |
| ----------- | ------------ | ----------- | ---------------- |
| iOS/Android | Flutter      | Rust FFI    | Primary device   |
| Desktop     | Tauri        | Rust native | Secondary device |
| Web         | React + WASM | WASM        | Emergency only   |


**Rationale:**

- Flutter: Single codebase for iOS + Android
- Tauri: Smaller than Electron, Rust integration
- Web: Accessibility, but with security warnings



### 6.3 Multi-Device Sync

**Decision:** Primary Device Coordinates Sync  
**Status:** ✅ Accepted

**Flow:**

```
Primary Device (Phone)
    ↓ (secure channel)
Secondary Devices (Desktop, Tablet)
    ↓
All devices can send/receive independently
    ↓
Primary can revoke any secondary device
```

**Security:**

- Each device has independent keypair
- Compromise of one device doesn't affect others
- Revocation propagated in <5 minutes

---



## 7. Deployment Architecture



### 7.1 Node Deployment

**Decision:** Single Docker Container per Node  
**Status:** ✅ Accepted

**Docker Compose:**

```yaml
services:
  sovereignchat-node:
    image: sovereignchat/node:latest
    ports:
      - "8443:8443"  # REST API
      - "9443:9443"  # gRPC
    volumes:
      - ./config:/app/config
      - ./data:/app/data
```

**Rationale:**

- One command to deploy (`docker-compose up -d`)
- Easy updates (`docker-compose pull && docker-compose up -d`)
- Isolated from host system (security)



### 7.2 Monitoring Stack

**Decision:** Prometheus + Grafana (Optional)  
**Status:** ✅ Accepted

**Included in Docker Compose:**

- Prometheus: Metrics collection
- Grafana: Dashboards and alerts

**Key Metrics:**

- `sc_messages_stored_total`
- `sc_active_connections`
- `sc_bandwidth_bytes_total`
- `sc_uptime_seconds`



### 7.3 Scaling Strategy

**Decision:** Horizontal Scaling (Add Nodes)  
**Status:** ✅ Accepted

**Not Vertical Scaling:**

- ❌ Don't make single node more powerful
- ✅ Add more nodes to the network

**Rationale:**

- Decentralized by design
- No single point of failure
- Geographic distribution improves privacy

---



## 8. Module Extraction Strategy



### 8.1 When to Extract

**Decision:** Extract Module to Microservice When:


| Criterion                  | Threshold                           | Action              |
| -------------------------- | ----------------------------------- | ------------------- |
| **Independent Scaling**    | Module needs 10x resources          | Extract             |
| **Independent Deployment** | Different release cycle             | Extract             |
| **Code Size**              | >10,000 LOC                         | Consider extraction |
| **External Reuse**         | Another project needs it standalone | Extract             |
| **Team Ownership**         | Different team owns module          | Extract             |




### 8.2 Extraction Process

**Step 1: Define Trait (Already Done)**

```rust
// crates/sovereign-storage/src/lib.rs
#[async_trait]
pub trait MessageStorage: Send + Sync {
    async fn store(&self, message: EncryptedMessage) -> Result<MessageId>;
    async fn retrieve(&self, swarm_id: &str) -> Result<Vec<EncryptedMessage>>;
    async fn delete(&self, message_id: &MessageId) -> Result<()>;
}
```

**Step 2: Create gRPC Implementation**

```rust
// services/message-storage/src/client.rs
pub struct GrpcMessageStorageClient {
    channel: Channel,
}

#[async_trait]
impl MessageStorage for GrpcMessageStorageClient {
    async fn store(&self, message: EncryptedMessage) -> Result<MessageId> {
        // Call remote service via gRPC
        let response = self.channel.store(message).await?;
        Ok(response.message_id)
    }
    // ...
}
```

**Step 3: Update Composition Root**

```rust
// Before (monolith)
let storage = SqliteMessageStorage::new(&config.db_url).await;

// After (microservice)
let storage = GrpcMessageStorageClient::connect("http://storage:8080").await;

// Rest of code unchanged ✅
```



### 8.3 Extraction Priority


| Module            | Extraction Priority         | Estimated Timeline       |
| ----------------- | --------------------------- | ------------------------ |
| Message Storage   | High (scales independently) | Month 18+                |
| Identity Service  | Medium (security critical)  | Month 24+                |
| Swarm Coordinator | Low (tightly coupled)       | Month 30+                |
| Recovery Vault    | Low (low traffic)           | Never (keep in monolith) |


---



## 9. Code Reuse Strategy



### 9.1 Crate Publication

**Decision:** Publish Core Crates to crates.io  
**Status:** ✅ Accepted

**Published Crates:**


| Crate                | Version | License | Public API                    |
| -------------------- | ------- | ------- | ----------------------------- |
| `sovereign-crypto`   | 0.1.0   | AGPLv3  | Identity, X3DH, Ratchet       |
| `sovereign-network`  | 0.1.0   | AGPLv3  | Onion routing, DHT            |
| `sovereign-protocol` | 0.1.0   | AGPLv3  | Message format, serialization |
| `sovereign-storage`  | 0.1.0   | AGPLv3  | Storage traits, SQLite impl   |


**Benefits:**

- Other projects can reuse our crypto (ecosystem growth)
- External contributors can improve crates
- Semantic versioning forces API discipline



### 9.2 Reuse in Other Projects

**Example: Using sovereign-crypto in Another Project**

```toml
# Another project's Cargo.toml
[dependencies]
sovereign-crypto = "0.1"
```

```rust
// Another project's code
use sovereign_crypto::{Identity, X3DH, DoubleRatchet};

let identity = Identity::generate();
let session = X3DH::initiate(&my_identity, &their_prekeys)?;
```

**No SovereignChat server required!** ✅

### 9.3 Internal Reuse

**Decision:** All Server Code Uses Published Crates  
**Status:** ✅ Accepted

**Rationale:**

- Dogfooding ensures crates work correctly
- No special internal APIs (everything public)
- Version compatibility enforced

---



## 10. Scalability Decisions



### 10.1 Performance Targets


| Metric              | Target     | Measurement               |
| ------------------- | ---------- | ------------------------- |
| Key Generation      | <2s        | Mid-range mobile device   |
| Message Send        | <1s        | Local to network accepted |
| Message Delivery    | <2s        | Sender to receiver (p95)  |
| X3DH Handshake      | <500ms     | Key exchange complete     |
| File Encrypt (10MB) | <5s        | Start to finish           |
| Server Throughput   | 1000 msg/s | Single node               |
| Server Latency      | <100ms     | API response (p95)        |




### 10.2 Bottleneck Analysis


| Component         | Current Bottleneck | Mitigation                                   |
| ----------------- | ------------------ | -------------------------------------------- |
| Crypto Operations | CPU-bound          | ARM crypto instructions, parallel processing |
| Database          | I/O-bound          | Connection pooling, query optimization       |
| Network           | Bandwidth          | Cover traffic modes, compression             |
| Storage           | Disk space         | TTL-based deletion, erasure coding           |




### 10.3 Scaling Plan

**Phase 1 (0-10,000 users):**

- Single node per operator
- SQLite database
- No extraction needed

**Phase 2 (10,000-100,000 users):**

- Extract Message Storage to dedicated service
- PostgreSQL for high-volume tables
- Load balancer for multiple nodes

**Phase 3 (100,000+ users):**

- Extract Identity Service
- Distributed storage (multiple regions)
- CDN for static assets (app downloads, etc.)

---



## Appendix A: Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                    SOVEREIGNCHAT ARCHITECTURE                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  CLIENTS (Local-First)                                          │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐                       │
│  │  Mobile  │  │ Desktop  │  │   Web    │                       │
│  │ Flutter  │  │  Tauri   │  │  React   │                       │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘                       │
│       │             │             │                             │
│       └─────────────┼─────────────┘                             │
│                       │ HTTPS/TLS 1.3                           │
│                       ▼                                         │
│  ─────────────────────────────────────────────────────────────  │
│                       │                                         │
│  NODE NETWORK (Distributed Federation)                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │   Node 1    │  │   Node 2    │  │   Node 3    │              │
│  │  ┌───────┐  │  │  ┌───────┐  │  │  ┌───────┐  │              │
│  │  │Modules│  │  │  │Modules│  │  │  │Modules│  │              │
│  │  │ ┌───┐ │  │  │  │ ┌───┐ │  │  │  │ ┌───┐ │  │              │
│  │  │ │Msg│ │  │  │  │ │Msg│ │  │  │  │ │Msg│ │  │              │
│  │  │ └───┘ │  │  │  │ └───┘ │  │  │  │ └───┘ │  │              │
│  │  │ ┌───┐ │  │gRPC │ ┌───┐ │  │gRPC │ ┌───┐ │  │              │
│  │  │ │ID │ │◄─┼──── ┤─│ID │ │◄─┼──── ┤─│ID │ │  │              │
│  │  │ └───┘ │  │  │  │ └───┘ │  │  │  │ └───┘ │  │              │
│  │  │ ┌───┐ │  │  │  │ ┌───┐ │  │  │  │ ┌───┐ │  │              │
│  │  │ │DB │ │  │  │  │ │DB │ │  │  │  │ │DB │ │  │              │
│  │  │ └───┘ │  │  │  │ └───┘ │  │  │  │ └───┘ │  │              │
│  │  └───────┘  │  │  └───────┘  │  │  └───────┘  │              │
│  │  SQLite     │  │  SQLite     │  │  SQLite     │              │
│  └─────────────┘  └─────────────┘  └─────────────┘              │
│                                                                 │
│  REUSABLE CRATES (Published on crates.io)                       │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │ sovereign-  │  │ sovereign-  │  │ sovereign-  │              │
│  │   crypto    │  │  network    │  │  storage    │              │
│  └─────────────┘  └─────────────┘  └─────────────┘              │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---



## Appendix B: Decision Log


| Date       | Decision                    | Status     | Owner    |
| ---------- | --------------------------- | ---------- | -------- |
| 2026-01-10 | Modular Monolith            | ✅ Accepted | Dev Team |
| 2026-01-10 | Rust + Tokio                | ✅ Accepted | Dev Team |
| 2026-01-10 | SQLite + SQLCipher          | ✅ Accepted | Dev Team |
| 2026-01-10 | Onion Routing (3-5 hops)    | ✅ Accepted | Dev Team |
| 2026-01-10 | Flutter + Tauri + React     | ✅ Accepted | Dev Team |
| 2026-01-10 | Publish crates to crates.io | ✅ Accepted | Dev Team |
| TBD        | Extract Message Storage     | ⏳ Pending  | TBD      |
| TBD        | Extract Identity Service    | ⏳ Pending  | TBD      |


---



## Appendix C: References

- [00_PROJECT_OVERVIEW.md](./00_PROJECT_OVERVIEW.md)
- [04_PHASE_4_SERVER_DATABASE.md](./04_PHASE_4_SERVER_DATABASE.md)
- [13_DEPLOYMENT_GUIDE.md](./13_DEPLOYMENT_GUIDE.md)
- [14_TESTING_STRATEGY.md](./14_TESTING_STRATEGY.md)

---

**End of Architecture Decision Record**