# Sprint 6: Server Implementation & API

**Duration:** 4 weeks  
**Phase:** 4 (Server & Database)  
**Goal:** Self-hostable server node with full API

## Week 1-2: Server Core

### Task 6.1: Server Binary & Configuration
- [ ] Create Rust server project (Axum + Tokio)
- [ ] Implement configuration file parsing (TOML/YAML)
- [ ] Add environment variable overrides
- [ ] Implement node key generation/storage
- [ ] Add health check endpoint

**Acceptance Criteria:**
```toml
# config.toml
[node]
id = "auto-generate"
bind_address = "0.0.0.0:8443"
data_dir = "/var/lib/sovereignchat"

[swarm]
assignment = "hash-based"
rotation_hours = 24
```

### Task 6.2: Database Layer
- [ ] Implement SQLite schema (all tables from Phase 4)
- [ ] Add SQLCipher encryption for sensitive data
- [ ] Implement connection pooling
- [ ] Add migration system (schema versioning)
- [ ] Implement automatic cleanup (TTL expiry)

**Acceptance Criteria:**
- All tables created correctly
- Encryption enabled for recovery vaults
- TTL cleanup runs every hour
- Migrations reversible

### Task 6.3: Message Storage API
- [ ] POST /api/v1/messages (store encrypted blob)
- [ ] GET /api/v1/messages/{swarm_id} (retrieve with pagination)
- [ ] DELETE /api/v1/messages/{message_id} (immediate deletion)
- [ ] Implement TTL tracking and auto-deletion
- [ ] Add delivery status updates

**Acceptance Criteria:**
- Message stored in <50ms (p95)
- Retrieval returns all undelivered messages
- Deletion immediate and verified
- TTL expiry automatic

## Week 3: Pre-Key & Swarm APIs

### Task 6.4: Pre-Key Management API
- [ ] GET /api/v1/prekeys/{sovereign_id} (download bundle)
- [ ] POST /api/v1/prekeys/upload (upload new pre-keys)
- [ ] Implement signature verification
- [ ] Track OPK usage (delete after first use)
- [ ] Add rate limiting (prevent enumeration)

**Acceptance Criteria:**
- Pre-key download <100ms
- Signature verification enforced
- OPK deleted after first use
- Rate limit: 100 requests/minute per IP

### Task 6.5: Swarm Management API
- [ ] GET /api/v1/swarm/{sovereign_id} (get swarm assignment)
- [ ] POST /api/v1/swarm/rotate (trigger node rotation)
- [ ] Implement hash-based swarm assignment
- [ ] Track node availability and reputation
- [ ] Handle swarm rebalancing

**Acceptance Criteria:**
- Swarm assignment deterministic (same ID = same swarm)
- Rotation executes every 24 hours
- Unavailable nodes replaced automatically

### Task 6.6: Recovery Vault API
- [ ] POST /api/v1/recovery/vault (create vault)
- [ ] GET /api/v1/recovery/vault/{vault_id} (retrieve fragment)
- [ ] Implement 24-hour TTL (hard-coded)
- [ ] Add guardian authentication
- [ ] Auto-delete after retrieval or expiry

**Acceptance Criteria:**
- Vault created in <100ms
- 24h TTL enforced (cannot be extended)
- Auto-delete after retrieval
- Guardian auth verified

## Week 4: gRPC & Federation

### Task 6.7: Node-to-Node gRPC Service
- [ ] Define protobuf schema (from Phase 4)
- [ ] Implement RouteMessage RPC
- [ ] Implement SyncSwarmState RPC
- [ ] Implement ReportNodeStatus RPC
- [ ] Implement RequestPreKey RPC
- [ ] Add TLS 1.3 for all gRPC connections

**Acceptance Criteria:**
```protobuf
rpc RouteMessage (OnionPacket) returns (RouteResponse);
// All 4 RPCs functional
// TLS 1.3 enforced
```

### Task 6.8: Federation Protocol (Tier 2)
- [ ] POST /federation/v1/handshake (server discovery)
- [ ] POST /federation/v1/message/relay (cross-server messaging)
- [ ] GET /federation/v1/user/lookup (find user's home server)
- [ ] Implement server reputation system
- [ ] Add Data Processing Agreement verification

**Acceptance Criteria:**
- Federation handshake completes
- Messages relay between federated servers
- GDPR compliance verified for federated partners

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| Server Binary | `server/src/main.rs` | Rust |
| REST API | `server/src/api/` | Rust + Axum |
| gRPC Service | `server/src/grpc/` | Rust + Tonic |
| Database Layer | `server/src/db/` | Rust + SQLx |
| Configuration | `server/config/` | TOML + Schema |
| Docker Image | `server/Dockerfile` | Docker |
| Tests | `tests/server/` | Rust + Integration |

## Definition of Done

- [ ] Server starts and listens on configured ports
- [ ] All REST endpoints functional
- [ ] All gRPC endpoints functional
- [ ] Database encrypted and migrated
- [ ] TTL auto-deletion working
- [ ] Docker image builds and runs
- [ ] Demo: Self-hosted node accepting messages

## Blockers

- SQLCipher performance on high-load (may need tuning)
- gRPC connection management under load

## Dependencies

- Sprint 1-5 completion (protocol defined)
- `axum` (REST framework)
- `tonic` (gRPC)
- `sqlx` (database)
- `sqlcipher` (encrypted SQLite)
- `tokio` (async runtime)