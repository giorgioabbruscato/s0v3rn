# Phase 4: Server Design & Data Architecture

## Objective
"Dumb server" that stores only encrypted blobs with automatic deletion.

## Technical Specifications

### 4.1 Server Capabilities

**CAN DO:**
- Store encrypted message blobs
- Route onion-encrypted traffic
- Manage swarm membership
- Track uptime/bandwidth (reputation)
- Delete data on user request

**CANNOT DO:**
- Read message content (E2EE)
- See sender/receiver relationship
- Access user identity (cryptographic ID only)
- Analyze traffic patterns
- Retain data beyond TTL

### 4.2 Database Schema

**USERS Table:**
```sql
CREATE TABLE users (
    sovereign_id VARCHAR(50) PRIMARY KEY,
    public_key_ed25519 BLOB,
    public_key_x25519 BLOB,
    profile_encrypted BLOB,
    pre_keys_pool JSON,
    last_seen TIMESTAMP,
    swarm_id VARCHAR(32),
    created_at TIMESTAMP,
    deleted_at TIMESTAMP
);
```

**MESSAGES Table:**
```sql
CREATE TABLE messages (
    message_id UUID PRIMARY KEY,
    recipient_swarm_id VARCHAR(32),
    sender_sovereign_id VARCHAR(50),
    message_blob BLOB,
    delivery_status ENUM,
    created_at TIMESTAMP,
    expires_at TIMESTAMP,
    ttl_seconds INTEGER
);
```

**SWARMS Table:**
```sql
CREATE TABLE swarms (
    swarm_id VARCHAR(32) PRIMARY KEY,
    node_ids JSON,
    created_at TIMESTAMP,
    last_rotation TIMESTAMP,
    status ENUM
);
```

**NODES Table:**
```sql
CREATE TABLE nodes (
    node_id UUID PRIMARY KEY,
    public_key BLOB,
    ip_address_hash VARCHAR(64),
    country_code CHAR(2),
    uptime_score FLOAT,
    bandwidth_provided BIGINT,
    credits_earned INTEGER,
    sponsor_organization VARCHAR(100),
    verified_badges JSON,
    registered_at TIMESTAMP,
    last_heartbeat TIMESTAMP
);
```

**RECOVERY_VAULTS Table:**
```sql
CREATE TABLE recovery_vaults (
    vault_id UUID PRIMARY KEY,
    user_sovereign_id VARCHAR(50),
    fragment_blob BLOB,
    guardian_id VARCHAR(50),
    created_at TIMESTAMP,
    expires_at TIMESTAMP,
    retrieved BOOLEAN
);
```

### 4.3 API Specification

**Client-Server (REST):**
```yaml
POST /api/v1/messages
  Request: { recipient_swarm_id, message_blob, ttl_seconds }
  Response: { message_id, status }

GET /api/v1/messages/{swarm_id}
  Request: { swarm_id, last_message_id, limit }
  Response: { messages: [...] }

DELETE /api/v1/messages/{message_id}
  Request: { message_id, deletion_signature }
  Response: { status: "deleted" }

GET /api/v1/prekeys/{sovereign_id}
  Response: { identity_key, signed_pre_keys, one_time_pre_keys }

POST /api/v1/prekeys/upload
  Request: { sovereign_id, pre_keys, signature }
  Response: { status: "uploaded", count }

GET /api/v1/swarm/{sovereign_id}
  Response: { swarm_id, node_list, public_keys }

POST /api/v1/recovery/vault
  Request: { user_id, fragment_blob, guardian_id, ttl_hours }
  Response: { vault_id, expires_at }
```

**Node-Node (gRPC):**
```protobuf
service NodeCommunication {
  rpc RouteMessage (OnionPacket) returns (RouteResponse);
  rpc SyncSwarmState (SwarmState) returns (SwarmAcknowledgment);
  rpc ReportNodeStatus (NodeHeartbeat) returns (StatusResponse);
  rpc RequestPreKey (PreKeyRequest) returns (PreKeyResponse);
}
```

### 4.4 Data Retention

| Data Type | Default TTL | User Configurable | Legal Basis |
|-----------|-------------|-------------------|-------------|
| Messages | 30 days | 1h - 1 year | Consent |
| One-Time Pre-Keys | After use | No | Contract |
| Signed Pre-Keys | 7 days | No | Contract |
| Recovery Vaults | 24 hours | No | Consent |
| Spam Reports | 90 days | No | Legitimate Interest |
| Node Reputation | Until deregistration + 30d | No | Contract |

### 4.5 GDPR API Endpoints

| Endpoint | GDPR Right | Implementation (TASK-105) |
|----------|------------|---------------------------|
| `DELETE /api/v1/messages/{id}` | Article 17 (per-message) | Capability + `deletion_signature` (TASK-080) |
| `POST /api/v1/dsar/erase` | Article 17 (subject fan-out) | Capability-bound erase of node-held rows |
| `GET /api/v1/dsar/export` | Article 15 (node-held access) | Opaque ciphertext/metadata for caller only |
| Portability (Art. 20) | Article 20 | **Client-only** mnemonic/sealed backup — not operator-complete JSON |
| `POST /consent/withdraw` | Article 7 | Not shipped (no account/consent registry); use erase + client wipe |

Counsel [#8] gates marketing claims. Operator runbook: `_config/privacy/dsar-operator-runbook.md`.

## Deliverables

| Item | Format | Location |
|------|--------|----------|
| Server Binary | Rust | `server/src/main.rs` |
| REST API | Rust + Axum | `server/src/api/` |
| gRPC Service | Rust + Tonic | `server/src/grpc/` |
| Database Layer | Rust + SQLx | `server/src/db/` |
| Docker Image | Dockerfile | `server/Dockerfile` |

## Acceptance Criteria

- [ ] Server cannot decrypt any stored data
- [ ] Automatic deletion at TTL expiry
- [ ] API responds in <100ms (p95)
- [ ] Handles 1000 concurrent connections
- [ ] GDPR export completes in <30 seconds

## Dependencies
- `axum` (REST framework)
- `tonic` (gRPC)
- `sqlx` (Database)
- `sqlcipher` (Encrypted SQLite)
- `tokio` (Async runtime)