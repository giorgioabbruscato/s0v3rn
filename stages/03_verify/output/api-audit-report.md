# OWASP API Security Top 10 (2023) — SovereignChat / s0v3rn

**Date:** 2026-10-14  
**Scope:** Code review of implemented API surfaces under `server/` (Axum REST + Tonic gRPC), outbound federation client, and related config. Clients under `web/`, `desktop/` call the same REST paths (smoke only).  
**Method:** Static review only — no live production probing.  
**Disposition default:** Deferred (unless noted).

---

## 1. Executive summary (by OWASP API category)

| Category | Verdict | Summary |
|----------|---------|---------|
| **API1 BOLA** | **Critical gaps** | Object IDs (`swarm_id`, `message_id`, `vault_id`, `sovereign_id`) authorize nothing. Any caller who can reach the node can read/overwrite/delete objects by ID. |
| **API2 Broken Auth** | **Critical gaps** | ADR capability-based auth (Ed25519 signature) is **not implemented**. REST and gRPC accept unauthenticated traffic. Recovery `guardian_token` is a non-empty check only. |
| **API3 BOPLA / exposure** | **Medium** | Responses are mostly opaque ciphertext (good for E2EE). Exposure risk is *unauthorized* access to those blobs and full prekey JSON, not password hashes. Mass-assignment of admin fields is limited (no roles), but ID fields in bodies act as write targets. |
| **API4 Resource consumption** | **High gaps** | Rate limiting exists **only** on prekey routes (100/min per `sovereign_id` bucket). Messages, federation relay, recovery vaults, push registration, and gRPC routing lack quotas; message TTL/size largely unbounded. |
| **API5 BFLA** | **High gaps** | Privileged-ish operations (swarm rotate, node reputation, federation peer admit) have no function-level auth. |
| **API6 Sensitive flows** | **Medium** | Prekey overwrite, vault overwrite, and federation “claim home” can be automated without proof-of-work / capability proofs. |
| **API7 SSRF** | **Low / Potential** | User-controlled URLs are not accepted on REST. Outbound fetches use **operator** peer / IPFS config. Redirect-following on federation clients is a residual risk if a peer is malicious. |
| **API8 Misconfiguration** | **High** | Default bind `0.0.0.0`, federation on, gRPC TLS optional, demo `db_key_hex`, no REST TLS/CORS/security-header middleware, `tower-http` unused. |
| **API9 Inventory** | **Medium** | Phase-4 / FEAT specs call for signatures and GDPR export routes that are **not** implemented. Path drift (`by-swarm`). No OpenAPI. Documented `sovereign-api` crate absent from tree. |
| **API10 Unsafe API consumption** | **Medium** | Federation client trusts peer JSON (`home_server`, handshake `ok`) without cryptographic peer identity. |

**Overall:** The node is intentionally a “dumb” ciphertext store, but **authorization is missing relative to project ADRs and Phase-4 API specs**. E2EE limits plaintext impact; availability, key-directory integrity, recovery fragments, and metadata still face serious API abuse if the REST/gRPC ports are reachable.

**Counts:** Critical **5** · High **7** · Medium **8** · Low **4** · Info **2** · Potential (included in Low/Medium titles) **2**  
**Endpoints audited:** **17** REST + **4** gRPC RPCs = **21** surfaces.

---

## 2. Auth model, tenancy, sensitive resources

### Auth model (as implemented)

| Mechanism | Status |
|-----------|--------|
| Passwords / sessions / JWT / API keys | Not used |
| Capability signatures (Ed25519) per ADR §4.3 | **Specified, not implemented** on any handler |
| Bearer / cookie auth | None |
| mTLS (node↔node) | **Specified** in architecture; gRPC has **optional server TLS only**, no client cert verification |
| Recovery `guardian_token` | Required non-empty on **create** only; **never stored or verified** on retrieve |
| Prekey rate bucket | Soft throttle only — not authentication |

### Tenancy model

- **Self-hosted node** holding blobs keyed by opaque IDs (`swarm_id`, `sovereign_id`, `vault_id`).
- No multi-tenant row-level ACL; isolation is supposed to be **cryptographic possession of keys** + knowledge of routing IDs.
- Federation adds cross-node lookup/relay with config peer list; inbound federation has no peer crypto auth.

### Sensitive resources

| Resource | Sensitivity |
|----------|-------------|
| Message ciphertext blobs | High (metadata + traffic; content opaque) |
| PreKey bundles | High (identity/SPK/OPK material for session setup) |
| Recovery vault fragments | **Critical** (Shamir share material) |
| Swarm assignments | Medium (routing metadata) |
| Push tokens | High (device wake credentials) |
| Node reputation / federation peer status | Medium (trust fabric) |
| SQLCipher DB key | Critical (config/env — not an HTTP resource, but default demo key in TOML) |

---

## 3. Endpoint inventory

### REST (`server/src/api/`)

| Method | Path | Status |
|--------|------|--------|
| `GET` | `/health` | **N/A** — liveness only; no auth surface beyond availability signal |
| `POST` | `/api/v1/messages` | **Audited — 2 findings** (High API4 ×2; covered under Critical API2 systemic) |
| `GET` | `/api/v1/messages/by-swarm/{swarm_id}` | **Audited — 1 finding** (Critical API1) |
| `DELETE` | `/api/v1/messages/{message_id}` | **Audited — 1 finding** (Critical API1) |
| `GET` | `/api/v1/prekeys/{sovereign_id}` | **Audited — 1 finding** (Medium API4 rate-key design; public download may be intentional) |
| `POST` | `/api/v1/prekeys/upload` | **Audited — 2 findings** (Critical API1 overwrite; Medium OPK consume) |
| `GET` | `/api/v1/swarm/{sovereign_id}` | **Audited — 1 finding** (Low API3 enumeration) |
| `POST` | `/api/v1/swarm/rotate` | **Audited — 1 finding** (High API1/API5) |
| `POST` | `/api/v1/recovery/vault` | **Audited — 2 findings** (Critical guardian theater; Medium overwrite) |
| `GET` | `/api/v1/recovery/vault/{vault_id}` | **Audited — 1 finding** (Critical API1) |
| `POST` | `/api/v1/devices/push` | **Audited — 1 finding** (Low API4 memory growth) |
| `POST` | `/federation/v1/handshake` | **Audited — 2 findings** (High/Medium API5/API2) |
| `POST` | `/federation/v1/message/relay` | **Audited — 1 finding** (High API4 + unauthenticated store) |
| `GET` | `/federation/v1/user/lookup` | **Audited — 2 findings** (Medium API6 claim-home; Medium API10 trust) |

### gRPC (`NodeService` — `server/proto/node.proto` / `server/src/grpc.rs`)

| RPC | Status |
|-----|--------|
| `RouteMessage` | **Audited — 1 finding** (High API2 no client auth; size cap 4096 is a positive control) |
| `SyncSwarmState` | **Audited — clean** for BOPLA field projection; **still** covered by systemic unauthenticated gRPC (High API2) |
| `ReportNodeStatus` | **Audited — 1 finding** (High API5 reputation write) |
| `RequestPreKey` | **Audited — clean** relative to REST download semantics; same unauthenticated gRPC caveat |

### Specified but not implemented (inventory)

| Spec reference | Status |
|----------------|--------|
| `deletion_signature` on message delete (Phase 4) | **N/A — not implemented** |
| `signature` on prekey upload (Phase 4) | **N/A — not implemented** |
| GDPR `GET /user/data`, portability, consent withdraw | **N/A — not implemented** |
| OpenAPI / `sovereign-api` crate | **N/A — absent from repo** |
| GraphQL / tRPC / Server Actions / webhooks | **N/A — none present** |

### Outbound / consumed APIs

| Client | Status |
|--------|--------|
| `FederationClient` → peer REST | **Audited — findings** (API10 + Potential API7 redirects) |
| Kubo IPFS HTTP (`sovereign-storage`) | **Audited — clean for SSRF from HTTP clients** (operator `api_url` only; not request-user-controlled) |

---

## 4. Detailed findings

#### [Critical] API2: Capability-based authentication not enforced on REST

**Endpoint:** `* /api/v1/*` and `/federation/v1/*` (all mutating/reading handlers)  
**Handler:** `server/src/api/mod.rs:16` (router; no auth layer)  
**CWE:** CWE-306 (Missing Authentication for Critical Function)

**Description:** Architecture ADR §4.3 requires proving key ownership via request signatures before data access. The Axum router merges handlers with **zero** auth middleware, extractors, or signature verification. Integration tests intentionally succeed without credentials.

**Proof of concept:**
```http
POST /api/v1/messages HTTP/1.1
Host: node:8443
Content-Type: application/json

{"message_id":"m1","swarm_id":"s1","ciphertext_hex":"00","ttl_secs":60}
```
(No `Authorization` / signature headers required — expect `201`.)

**Vulnerable Code:**
```16:26:server/src/api/mod.rs
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(health::router())
        .merge(messages::router())
        // ...
        .with_state(state)
}
```

**Remediation:** Introduce a signed envelope (identity pubkey + signature over method|path|body hash|timestamp|nonce). Reject if verify fails or skew/nonce replay. Align with Phase-4 `signature` / `deletion_signature` fields. Prefer failing closed when auth config is incomplete.

**Verification:** In test env, replay ADR example: request without signature → `401`; with valid Ed25519 signature over canonical bytes → success; with another identity’s signature → `401`.

**Disposition:** Deferred

---

#### [Critical] API1: Message ciphertext readable by swarm_id without ownership check

**Endpoint:** `GET /api/v1/messages/by-swarm/{swarm_id}`  
**Handler:** `server/src/api/messages.rs:51`  
**CWE:** CWE-639 (Authorization Bypass Through User-Controlled Key)

**Description:** Retrieval filters only by `swarm_id` and TTL/delivered flags. Anyone who learns or guesses a swarm id (or shares a node) can pull up to 100 ciphertext blobs. UUIDs/swarm ids are not access control.

**Proof of concept:**
```http
GET /api/v1/messages/by-swarm/victim-swarm-id HTTP/1.1
Host: node:8443
```

**Vulnerable Code:**
```51:66:server/src/api/messages.rs
async fn retrieve(
    State(state): State<AppState>,
    Path(swarm_id): Path<String>,
) -> Result<Json<Vec<MsgOut>>, StatusCode> {
    let rows = state
        .db
        .get_messages(&swarm_id, 100)
        // ...
    Ok(Json(out))
}
```

**Remediation:** Require a capability proof bound to that swarm (e.g. signature by a device key registered for the swarm, or a fetch token issued at store time). Do not treat swarm_id secrecy as ACL.

**Verification:** Store as identity A; authenticate as B requesting A’s swarm → `404`/`403`, not `200` with ciphertext.

**Disposition:** Deferred

---

#### [Critical] API1: Message delete without deletion capability

**Endpoint:** `DELETE /api/v1/messages/{message_id}`  
**Handler:** `server/src/api/messages.rs:69`  
**CWE:** CWE-639

**Description:** Phase-4 specifies `deletion_signature`. Implementation deletes solely by `message_id` with no proof. Enables targeted erasure / DoS against undelivered mailboxes.

**Proof of concept:**
```http
DELETE /api/v1/messages/victim-message-id HTTP/1.1
Host: node:8443
```
Expect `204` if id exists.

**Vulnerable Code:**
```69:77:server/src/api/messages.rs
async fn delete_msg(
    State(state): State<AppState>,
    Path(message_id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    state
        .db
        .delete_message(&message_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(StatusCode::NO_CONTENT)
}
```

**Remediation:** Require `deletion_signature` over `message_id` (and optionally swarm) verifying a key authorized at store time; or single-use delete tokens.

**Verification:** Delete without signature → `401`; with wrong key → `401`; with correct key → `204` and row gone.

**Disposition:** Deferred

---

#### [Critical] API1: Recovery vault fragment retrievable by vault_id alone

**Endpoint:** `GET /api/v1/recovery/vault/{vault_id}`  
**Handler:** `server/src/api/recovery.rs:49`  
**CWE:** CWE-639 / CWE-287

**Description:** `take_vault` returns sealed Shamir fragment material to any caller who knows `vault_id`. Create-side `guardian_token` is never consulted on retrieve. Single-retrieve-delete helps against replay after theft but does not stop the first unauthorized take.

**Proof of concept:**
```http
GET /api/v1/recovery/vault/v1 HTTP/1.1
Host: node:8443
```
Expect JSON with `fragment_hex` if vault exists.

**Vulnerable Code:**
```49:60:server/src/api/recovery.rs
async fn retrieve(
    State(state): State<AppState>,
    Path(vault_id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let frag = state
        .db
        .take_vault(&vault_id)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(serde_json::json!({
        "vault_id": vault_id,
        "fragment_hex": hex::encode(frag),
    })))
}
```

**Remediation:** Store a hash of a high-entropy guardian secret at create; require presentation (timing-safe compare) on retrieve. Bind vault_id to guardian pubkey + signed challenge. Use unguessable vault ids (≥128-bit random) as defense in depth only.

**Verification:** Create with token T; GET without token → `401`; GET with wrong token → `401`; GET with T → fragment once, second GET → `404`.

**Disposition:** Deferred

---

#### [Critical] API1: Prekey upload overwrites arbitrary sovereign_id bundles

**Endpoint:** `POST /api/v1/prekeys/upload`  
**Handler:** `server/src/api/prekeys.rs:27`  
**CWE:** CWE-639 / CWE-862

**Description:** Body supplies `sovereign_id`; server `INSERT OR REPLACE`s the bundle without proving the caller controls that identity. Attackers can poison the key directory (MITM setup against new sessions) or DoS victims’ OPK pools. Phase-4 required an upload `signature`.

**Proof of concept:**
```http
POST /api/v1/prekeys/upload HTTP/1.1
Host: node:8443
Content-Type: application/json

{"sovereign_id":"Sov_victim","bundle":{"identity_key":"aa","signed_pre_keys":[{"id":1}]}}
```

**Vulnerable Code:**
```27:43:server/src/api/prekeys.rs
async fn upload(
    State(state): State<AppState>,
    Json(body): Json<UploadBody>,
) -> Result<StatusCode, StatusCode> {
    rate(&state, &format!("up:{}", body.sovereign_id))?;
    // ...
    state
        .db
        .put_prekeys(&body.sovereign_id, &bytes)
```

**Remediation:** Require Ed25519 signature by the bundle’s identity key over the canonical bundle bytes + sovereign_id; verify server-side before replace. Optionally reject identity_key mismatch vs registered id.

**Verification:** Upload forged bundle for victim without victim key → `401`; with victim signature → `201`; clients reject MITM via existing `verify_signatures` paths.

**Disposition:** Deferred

---

#### [High] API2: Recovery guardian_token is presence-only (broken auth)

**Endpoint:** `POST /api/v1/recovery/vault`  
**Handler:** `server/src/api/recovery.rs:31`  
**CWE:** CWE-287

**Description:** Empty token → `401`; any non-empty string is accepted and discarded. Token is not hashed, stored, or bound to the vault. Provides false sense of guardian authentication.

**Proof of concept:**
```http
POST /api/v1/recovery/vault HTTP/1.1
Content-Type: application/json

{"vault_id":"v1","fragment_hex":"abcd","guardian_token":"x"}
```
Expect `200` — token `"x"` never checked again.

**Vulnerable Code:**
```31:46:server/src/api/recovery.rs
async fn create(
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<Json<CreateOut>, StatusCode> {
    if body.guardian_token.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let frag = hex::decode(&body.fragment_hex).map_err(|_| StatusCode::BAD_REQUEST)?;
    state
        .db
        .create_vault(&body.vault_id, &frag)
```

**Remediation:** Persist `SHA-256(token)` or Argon2id hash; require token on GET; use `subtle` constant-time compare. Prefer public-key guardian approval flow.

**Verification:** Create with token A; retrieve with B → fail; with A → success once.

**Disposition:** Deferred

---

#### [High] API2: gRPC NodeService accepts unauthenticated clients (no mTLS)

**Endpoint:** gRPC `NodeService/*`  
**Handler:** `server/src/grpc.rs:141`  
**CWE:** CWE-306

**Description:** Architecture requires TLS 1.3 + mTLS between nodes. Implementation optionally loads a **server** identity PEM; there is no `ClientTlsConfig` / client CA requirement. Cleartext is allowed when `grpc_tls.require=false` (default). Any network peer can `RouteMessage`, `ReportNodeStatus`, `RequestPreKey`, `SyncSwarmState`.

**Proof of concept:**
```text
# Against a plaintext or TLS-only server (no client cert):
grpcurl -plaintext host:8444 sovereign.node.NodeService/ReportNodeStatus \
  -d '{"node_id":"YXR0YWNrZXI=","reputation":9.9,"available":true}'
```

**Vulnerable Code:**
```146:158:server/src/grpc.rs
    let svc = NodeServiceServer::new(NodeSvc::new(state));
    let mut builder = Server::builder();
    if let Some(mat) = tls {
        let identity = Identity::from_pem(mat.cert_pem, mat.key_pem);
        builder = builder.tls_config(ServerTlsConfig::new().identity(identity))?;
        // no client_ca_root / mutual TLS
```

**Remediation:** When `require=true`, configure tonic mutual TLS with a pinned client CA; reject connections without valid client certs. Keep cleartext bind restricted to loopback in config validation.

**Verification:** Connect without client cert → fail; with untrusted cert → fail; with enrolled cert → RPC succeeds.

**Disposition:** Deferred

---

#### [High] API5: Unauthenticated node reputation / availability writes

**Endpoint:** gRPC `ReportNodeStatus` (also elevated via REST federation handshake)  
**Handler:** `server/src/grpc.rs:102`  
**CWE:** CWE-862

**Description:** Callers set arbitrary `node_id`, `reputation`, and `available`. Federation handshake similarly `put_node_status(peer, 1.0, true)` without peer auth. Distorts swarm health / trust inputs.

**Proof of concept:**
```text
ReportNodeStatus { node_id: "victim-node", reputation: 0.0, available: false }
```

**Vulnerable Code:**
```102:112:server/src/grpc.rs
    async fn report_node_status(
        &self,
        request: Request<NodeStatus>,
    ) -> Result<Response<StatusAck>, Status> {
        let st = request.into_inner();
        let id = String::from_utf8_lossy(&st.node_id).to_string();
        self.state
            .db
            .put_node_status(&id, st.reputation, st.available)
```

**Remediation:** Only accept status from mTLS-authenticated peer matching `node_id` in cert SAN; clamp reputation updates server-side; rate-limit.

**Verification:** Spoofed status for another node_id → rejected; self-report under own cert → accepted within bounds.

**Disposition:** Deferred

---

#### [High] API1 / API5: Swarm rotate rewrites any sovereign_id assignment

**Endpoint:** `POST /api/v1/swarm/rotate`  
**Handler:** `server/src/api/swarm.rs:50`  
**CWE:** CWE-639 / CWE-862

**Description:** Any client can set `sovereign_id` + `directory` and persist a new 7-node assignment. Hijacks routing metadata for victims.

**Proof of concept:**
```http
POST /api/v1/swarm/rotate HTTP/1.1
Content-Type: application/json

{"sovereign_id":"Sov_victim","directory":["n0","n1","n2","n3","n4","n5","n6","n7"]}
```

**Vulnerable Code:**
```50:66:server/src/api/swarm.rs
async fn rotate(
    State(state): State<AppState>,
    Json(body): Json<RotateBody>,
) -> Result<Json<SwarmOut>, StatusCode> {
    if body.directory.len() < 7 {
        return Err(StatusCode::BAD_REQUEST);
    }
    // ...
    state
        .db
        .put_swarm(&body.sovereign_id, &nodes_json, epoch)
```

**Remediation:** Rotate only when signed by the sovereign identity (or node operator admin key). Prefer server-driven assignment from authenticated directory gossip, not client-supplied directories without auth.

**Verification:** Rotate for victim without signature → `401`; signed by victim → `200` and epoch bump.

**Disposition:** Deferred

---

#### [High] API4: Missing rate limits on messages, federation, recovery, push

**Endpoint:** `POST /api/v1/messages`, `POST /federation/v1/message/relay`, `POST /api/v1/recovery/vault`, `POST /api/v1/devices/push`  
**Handler:** respective modules; contrast `server/src/api/prekeys.rs:59`  
**CWE:** CWE-770

**Description:** Only prekey upload/download call `rate_allow`. Other write paths allow unbounded request rates → DB growth, disk fill, memory growth (push map).

**Proof of concept:**
```bash
# Illustrative loop shape only — do not run against production
for i in $(seq 1 10000); do
  curl -s -X POST "$HOST/api/v1/messages" -H 'content-type: application/json' \
    -d "{\"message_id\":\"m$i\",\"swarm_id\":\"flood\",\"ciphertext_hex\":\"00\",\"ttl_secs\":86400}"
done
```

**Vulnerable Code:** Message `store` has no `rate()` call (`messages.rs:39-48`).

**Remediation:** Per-IP / per-capability token bucket via tower middleware; separate tighter limits on recovery and federation; reject when DB size watermark exceeded.

**Verification:** Exceed configured RPS → `429`; under limit → success.

**Disposition:** Deferred

---

#### [High] API4: Unbounded message TTL and ciphertext size on store

**Endpoint:** `POST /api/v1/messages`  
**Handler:** `server/src/api/messages.rs:39` / `server/src/db.rs:229`  
**CWE:** CWE-770

**Description:** `ttl_secs` is attacker-controlled with no max; ciphertext length only constrained by Axum’s default body limit (no explicit `DefaultBodyLimit`). gRPC onion path caps at 4096 bytes — REST does not. Enables long-lived storage DoS.

**Proof of concept:**
```http
POST /api/v1/messages
Content-Type: application/json

{"message_id":"big","swarm_id":"s","ciphertext_hex":"<large hex>","ttl_secs":315360000}
```

**Vulnerable Code:**
```229:247:server/src/db.rs
    pub fn store_message(
        &self,
        message_id: &str,
        swarm_id: &str,
        ciphertext: &[u8],
        ttl_secs: i64,
    ) -> Result<(), DbError> {
        if message_id.is_empty() || swarm_id.is_empty() || ciphertext.is_empty() {
            return Err(DbError::Invalid);
        }
        let expires = Self::now() + ttl_secs;
```

**Remediation:** Enforce `ttl_secs` in `[min, max]` (e.g. 1h–30d per Phase-4 table); cap ciphertext bytes (align with onion 4KiB or documented max); set explicit `DefaultBodyLimit`.

**Verification:** Oversize body / TTL → `400`; valid bounds → `201`.

**Disposition:** Deferred

---

#### [High] API8: Insecure-by-default node networking and secrets

**Endpoint:** process bind / config (affects all APIs)  
**Handler:** `server/config/default.toml` / `server/src/config.rs`  
**CWE:** CWE-1188 / CWE-798

**Description:** Defaults: `bind_address = "0.0.0.0:8443"`, `grpc_address = "0.0.0.0:8444"`, `federation.enabled = true`, `grpc_tls.require = false`, and a **hard-coded demo** `db_key_hex`. REST has no in-process TLS. Combined with missing auth, a naive deploy exposes the full attack surface.

**Proof of concept:** Start with default.toml on a public host; remote `GET /health` and unauthenticated API calls succeed (operator verification only).

**Vulnerable Code:**
```1:15:server/config/default.toml
[node]
id = "auto-generate"
bind_address = "0.0.0.0:8443"
grpc_address = "0.0.0.0:8444"
...
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[node.grpc_tls]
require = false
```

**Remediation:** Default bind `127.0.0.1`; refuse start if public bind without TLS+auth flags; require env-provided DB key (no demo key in prod profile); document reverse-proxy TLS.

**Verification:** Prod profile without key/TLS → process exits; with proper secrets → starts on intended interface only.

**Disposition:** Deferred

---

#### [Medium] API1: Unauthorized OPK consume via upload body

**Endpoint:** `POST /api/v1/prekeys/upload`  
**Handler:** `server/src/api/prekeys.rs:40`  
**CWE:** CWE-639

**Description:** Optional `consume_opk_id` marks OPKs used for the given `sovereign_id` without ownership proof — accelerates OPK exhaustion.

**Proof of concept:**
```json
{"sovereign_id":"Sov_victim","bundle":{"identity_key":"aa","signed_pre_keys":[{"id":1}]},"consume_opk_id":1}
```

**Vulnerable Code:**
```40:42:server/src/api/prekeys.rs
    if let Some(opk) = body.consume_opk_id {
        let _ = state.db.consume_opk(&body.sovereign_id, opk);
    }
```

**Remediation:** Only allow consume when upload is identity-signed, or move consume to a separate authenticated one-time claim tied to X3DH transcript.

**Verification:** Unsigned consume → ignored/401; signed → recorded once.

**Disposition:** Deferred

---

#### [Medium] API6: Federation lookup claims home for unknown sovereign_ids

**Endpoint:** `GET /federation/v1/user/lookup?sovereign_id=`  
**Handler:** `server/src/api/federation.rs:135`  
**CWE:** CWE-807

**Description:** If local swarm missing and peers miss/empty, handler **defaults** to claiming `home_server = this node.id` for any id. Enables namespace squatting / confused routing in federation meshes.

**Proof of concept:**
```http
GET /federation/v1/user/lookup?sovereign_id=Sov_never_seen HTTP/1.1
```
Expect `home_server` equal to local node id.

**Vulnerable Code:**
```135:140:server/src/api/federation.rs
    Ok(Json(json!({
        "sovereign_id": q.sovereign_id,
        "home_server": state.config.node.id,
    })))
```

**Remediation:** Return `404` when unknown; only answer for ids with local proof of registration; sign lookup responses.

**Verification:** Unknown id → `404`; registered id → signed home claim.

**Disposition:** Deferred

---

#### [Medium] API5 / API2: Federation handshake admits peers on honor system

**Endpoint:** `POST /federation/v1/handshake`  
**Handler:** `server/src/api/federation.rs:37`  
**CWE:** CWE-306

**Description:** With federation enabled, any client sending `dpa_accepted: true` and a non-empty `peer_server` is recorded as available reputation 1.0. No mutual auth, DPA evidence, or allow-list check against configured peers.

**Proof of concept:**
```json
{"peer_server":"attacker.example","dpa_accepted":true}
```

**Vulnerable Code:**
```44:51:server/src/api/federation.rs
    if !body.dpa_accepted || body.peer_server.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    state
        .db
        .put_node_status(&body.peer_server, 1.0, true)
```

**Remediation:** Require mTLS or signed challenge; only accept handshakes from `federation.peers` allow-list; store DPA attestation out of band.

**Verification:** Random peer → `403`; allow-listed authenticated peer → `200`.

**Disposition:** Deferred

---

#### [Medium] API6: Recovery vault create overwrites existing vault_id

**Endpoint:** `POST /api/v1/recovery/vault`  
**Handler:** `server/src/db.rs:371`  
**CWE:** CWE-668

**Description:** `INSERT OR REPLACE` lets an attacker replace a pending vault fragment if they learn/guess `vault_id`, sabotaging recovery.

**Proof of concept:** Second `POST` with same `vault_id` and different `fragment_hex` succeeds and replaces prior share.

**Vulnerable Code:**
```375:378:server/src/db.rs
        conn.execute(
            "INSERT OR REPLACE INTO recovery_vaults(vault_id, fragment_sealed, expires_at, retrieved)
             VALUES (?1,?2,?3,0)",
```

**Remediation:** Use `INSERT` only; conflict → `409`. Mint server-side vault ids.

**Verification:** Duplicate vault_id → `409`; original fragment still retrievable with guardian secret.

**Disposition:** Deferred

---

#### [Medium] API4: Prekey rate limit keyed by sovereign_id (not client)

**Endpoint:** `GET|POST /api/v1/prekeys...`  
**Handler:** `server/src/api/prekeys.rs:59`  
**CWE:** CWE-770

**Description:** Buckets are `up:{sovereign_id}` / `dl:{sovereign_id}`. Attackers rotate victim ids or use many ids to bypass; victims’ buckets can be exhausted by others.

**Proof of concept:** 101 downloads of `Sov_victim` from any client → `429` for everyone using that id; attacker using fresh ids remains unlimited globally.

**Vulnerable Code:**
```59:65:server/src/api/prekeys.rs
fn rate(state: &AppState, bucket: &str) -> Result<(), StatusCode> {
    match state.db.rate_allow(bucket, 100, 60) {
```

**Remediation:** Rate by authenticated capability fingerprint and/or source IP **in addition to** per-id limits.

**Verification:** Single IP exceeding global limit → `429` even across ids; victim id not depletable solely by third parties without shared IP limits design trade-off documented.

**Disposition:** Deferred

---

#### [Medium] API8: No explicit body limits, CORS policy, or security headers

**Endpoint:** all REST  
**Handler:** `server/src/api/mod.rs` / `server/src/main.rs`  
**CWE:** CWE-16

**Description:** `tower-http` is a dependency but unused — no `CorsLayer`, `SetSensitiveHeaders`, `DefaultBodyLimit`, or security headers. Web smoke client (`web/src/chatSmoke.js`) calls REST from browsers without a defined CORS allow-list (browser-default deny may hide issues until CORS is added incorrectly).

**Proof of concept:** Inspect router construction — no middleware layers beyond state.

**Vulnerable Code:** Router ends at `.with_state(state)` with no layers (`api/mod.rs`).

**Remediation:** Add explicit body limit layer; if browser clients are supported, allow-list origins (never reflect arbitrary `Origin` with credentials); set baseline security headers at reverse proxy or via tower-http.

**Verification:** Oversized body → `413`; `Origin: https://evil.com` → no ACAO reflect.

**Disposition:** Deferred

---

#### [Medium] API9: Spec/inventory drift — signatures & GDPR routes missing

**Endpoint:** (documented) `DELETE /api/v1/messages/{id}` with signature; GDPR export routes  
**Handler:** Phase-4 `_config/phases/04_PHASE_4_SERVER_DATABASE.md` vs `server/src/api/`  
**CWE:** CWE-1059

**Description:** Published phase API includes `deletion_signature`, prekey `signature`, and GDPR endpoints (`GET /user/data`, portability, consent). Code omits these. Attackers prefer the live weaker surface; operators may believe controls exist.

**Proof of concept:** `GET /user/data` → `404` (absent); delete without signature → still works.

**Vulnerable Code:** N/A (absence). Inventory mismatch is the issue.

**Remediation:** Either implement controls or mark Phase-4 items explicitly as Wave-B / not shipped in OpenAPI and FEAT status. Publish OpenAPI generated from Axum routes.

**Verification:** OpenAPI lists exactly deployed routes; CI fails on drift.

**Disposition:** Deferred

---

#### [Medium] API10: Federation client trusts peer JSON without integrity

**Endpoint:** outbound `FederationClient::lookup` / `handshake` / `relay`  
**Handler:** `server/src/federation_client.rs:108`  
**CWE:** CWE-345

**Description:** Successful HTTP status + JSON deserialize is enough to adopt `home_server` or relay ack. No signature, mTLS identity binding, or pin of peer key. Compromised/malicious peer can lie about homes.

**Proof of concept:** Peer returns `{"sovereign_id":"Sov_x","home_server":"attacker-node"}` with HTTP 200 → client returns that home to callers.

**Vulnerable Code:**
```113:126:server/src/federation_client.rs
        let resp = self
            .http
            .get(&url)
            .query(&[("sovereign_id", sovereign_id)])
            .send()
            .await
            // ...
        resp.json::<LookupReply>()
```

**Remediation:** Mutual TLS to peers; signed lookup responses; allow-list peer certificates; validate `sovereign_id` echo and signature.

**Verification:** Tampered unsigned peer body → rejected; valid signed body → accepted.

**Disposition:** Deferred

---

#### [Low] API3: Swarm assignment readable without auth

**Endpoint:** `GET /api/v1/swarm/{sovereign_id}`  
**Handler:** `server/src/api/swarm.rs:32`  
**CWE:** CWE-200

**Description:** Public read of node list/epoch aids targeting and traffic analysis. May be intentional for routing; still an exposure without rate limits.

**Proof of concept:** `GET /api/v1/swarm/Sov_x`

**Vulnerable Code:** `get_swarm` returns nodes JSON with no auth (`swarm.rs:32-47`).

**Remediation:** Rate-limit; require capability for non-public directory modes; minimize fields.

**Verification:** Unauthenticated enumeration rate-limited; authenticated peers retain access.

**Disposition:** Deferred

---

#### [Low] API4: Push registration directory unbounded in memory

**Endpoint:** `POST /api/v1/devices/push`  
**Handler:** `server/src/api/push.rs:33` / `server/src/push.rs:160`  
**CWE:** CWE-770

**Description:** Unauthenticated register inserts into an in-memory `HashMap` with no max entries or TTL — memory exhaustion.

**Proof of concept:** Many POSTs with unique `device_id` values.

**Vulnerable Code:**
```162:170:server/src/push.rs
    pub fn register(&self, reg: PushRegistration) -> Result<(), String> {
        if reg.device_id.is_empty() || reg.push_token.is_empty() {
            return Err("PUSH_REGISTER_FAILED".into());
        }
        self.by_device
            .lock()
            ...
            .insert(reg.device_id.clone(), reg);
```

**Remediation:** Cap map size; require device attestation / capability; persist with TTL; rate-limit.

**Verification:** Registration beyond cap → `429`/`507`; under cap OK.

**Disposition:** Deferred

---

#### [Low] API8: gRPC internal errors may echo DB error strings

**Endpoint:** gRPC `RouteMessage` / `ReportNodeStatus`  
**Handler:** `server/src/grpc.rs:74`  
**CWE:** CWE-209

**Description:** `Status::internal(e.to_string())` can leak sqlite/driver details to clients.

**Proof of concept:** Trigger DB lock/failure path; observe `error` details in gRPC status message.

**Vulnerable Code:**
```71:74:server/src/grpc.rs
        self.state
            .db
            .store_message(&id, "onion-route", &pkt.packet, 3600)
            .map_err(|e| Status::internal(e.to_string()))?;
```

**Remediation:** Map to opaque `internal` codes; log server-side with request id only.

**Verification:** Forced DB error → generic client message; detailed log only locally.

**Disposition:** Deferred

---

#### [Potential Low] API7: Federation HTTP client follows redirects to peer URLs

**Endpoint:** outbound federation  
**Handler:** `server/src/federation_client.rs:34`  
**CWE:** CWE-918

**Description:** Peers are operator-configured (not end-user URLs), reducing classic SSRF. Client still uses `redirect::Policy::limited(3)`. A malicious allow-listed peer could 302 toward link-local/metadata endpoints from the node’s network perspective.

**Proof of concept:** (Lab) Configure peer that redirects to `http://169.254.169.254/`; observe whether node follows (do not run against cloud metadata in shared prod).

**Vulnerable Code:**
```34:37:server/src/federation_client.rs
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(3))
```

**Remediation:** `Policy::none()`; HTTPS-only peers; block private/link-local destinations on redirect.

**Verification:** Peer 302 to private IP → client error; no metadata body ingested.

**Disposition:** Deferred

---

#### [Info] API9: No GraphQL / webhooks / OpenAPI; path drift from Phase-4

**Endpoint:** N/A  
**Handler:** N/A  
**CWE:** CWE-1059

**Description:** No GraphQL/tRPC/webhook surfaces to audit. Live message retrieve path is `/api/v1/messages/by-swarm/{swarm_id}` vs Phase-4 `GET /api/v1/messages/{swarm_id}`. Document drift for operators and future audits.

**Proof of concept:** N/A

**Vulnerable Code:** N/A

**Remediation:** Single source of truth OpenAPI; update Phase-4 paths or add redirects.

**Verification:** Spec path list == router path list in CI.

**Disposition:** Deferred

---

#### [Info] API8: `/health` unauthenticated (expected)

**Endpoint:** `GET /health`  
**Handler:** `server/src/api/health.rs:14`  
**CWE:** N/A

**Description:** Returns `{"status":"ok"}` without auth. Acceptable for probes; ensure it does not grow into a detailed dependency dump.

**Proof of concept:** `GET /health` → `200`

**Vulnerable Code:** N/A (intentional)

**Remediation:** Keep minimal; avoid embedding versions/config.

**Verification:** Response stays status-only.

**Disposition:** Accepted Risk

---

## 5. Positive controls observed

- Message/prekey/vault **payloads are ciphertext or sealed blobs** (dumb-node / E2EE alignment).
- Prekey routes have **fixed-window rate limiting** (100/min).
- Message retrieve **LIMIT 100**.
- gRPC `RouteMessage` **rejects packets > 4096** bytes.
- Recovery vault **single-take** + 24h TTL + column seal.
- Push payload builder **rejects** body/title/sender keys (ADR-003).
- Federation client **timeouts**; peer base must be `http://` or `https://`.
- Config can **refuse start** when `grpc_tls.require=true` without certs; IPFS live requires `api_url`.
- Intentional **no PII logging** of ciphertext / sovereign ids at info level on federation paths.

---

## 6. Recommended remediation priority

1. **Ship capability signatures** (or equivalent) on all mutating REST + delete/retrieve of sensitive objects — close Critical API1/API2 cluster.  
2. **Fix recovery vault auth** (hash + require on GET; no OR REPLACE).  
3. **Enable mTLS for gRPC** and authenticate federation peers.  
4. **Global rate limits + TTL/size caps** on store/relay/push.  
5. **Harden defaults** (loopback bind, no demo DB key, TLS required profiles).  
6. **Reconcile inventory** (OpenAPI vs Phase-4 vs code).

---

## 7. Out of scope / not found

- GraphQL introspection, tRPC, Server Actions, Stripe-style webhooks — **not present**.  
- JWT `alg:none` / session cookie flags — **N/A** (no JWT/sessions).  
- Mass assignment of `role` / `is_admin` fields — **N/A** (no RBAC model in API).  
- Live production exploitation, credential stuffing, mass scanning — **refused / not performed**.
