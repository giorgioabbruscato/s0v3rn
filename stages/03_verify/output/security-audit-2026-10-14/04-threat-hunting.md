# Threat Hunt Report Package — SovereignChat

| Field | Value |
|-------|--------|
| **Hunt package** | Design-level + in-repo PEAK hunt (no live SIEM/EDR) |
| **Date** | 2026-10-14 |
| **Hunter** | Cursor Agent (threat-hunting skill) |
| **Scope** | Repository `/Users/giorgio/Documents/GitHub/s0v3rn` — code, specs, logging/metrics surfaces |
| **Authorization** | In-repo / design-level only; **no** production infrastructure queries |
| **Methodology** | PEAK (Prepare → Execute → Act → Knowledge) |
| **Layer 3 loaded** | `_config/architecture.md`, `security.md`, `crypto-security.md`, `project-overview.md`, `deployment.md`, `capacity-instrumentation-plan.md`, `security-review-scope-pack.md`, `features/FEAT-010-*`, `phases/02_PHASE_2_NETWORK_ROUTING.md` |

---

## 0. Architecture map (hunt surface)

```
┌──────────────┐  ┌──────────────┐  ┌──────────────┐
│ mobile       │  │ desktop      │  │ web (emerg.) │
│ Flutter+FFI  │  │ Tauri+Rust   │  │ React+WASM   │
└──────┬───────┘  └──────┬───────┘  └──────┬───────┘
       │                 │                 │
       └────────────┬────┴─────────────────┘
                    │ REST / gRPC (ciphertext only)
┌───────────────────▼───────────────────────────────────┐
│ server/ (sovereign-node) — dumb relay                 │
│  Axum REST :8443   │  Tonic gRPC :8444 (TLS optional) │
│  messages │ prekeys │ swarm │ recovery │ federation   │
│  push     │ health  │ SQLCipher node.db + rate_limits │
└───────────────────┬───────────────────────────────────┘
                    │
    crates: sovereign-crypto │ network │ protocol │ storage │ wasm
```

| Plane | Role in hunt | Observability that SHOULD exist |
|-------|--------------|----------------------------------|
| **Crypto** (`sovereign-crypto`) | E2EE, PoW, antispam, Shamir | Client-side deny logs; never secrets |
| **Network** (`sovereign-network`) | Onion, cover traffic, swarm | Packet size/hop metrics; no hop secrets |
| **Server REST/gRPC** | Store/relay ciphertext | Access logs, 429s, TLS mode, federation debug |
| **Clients** | Local-first keys | Keystore unlock failures; no PIN/mnemonic in logs |
| **Ops** | Self-host Prometheus/Grafana (planned) | `sc_*` metrics per capacity plan |

**Constraint:** Privacy-by-design forbids PII, keys, tokens, and plaintext in logs. Hunts must use aggregate counters, status codes, byte lengths, and redacted fingerprints — not identity reconstruction.

---

## 1. Prepare — Hunt hypotheses

Eight bounded hypotheses tailored to an E2EE / anonymous-routing / self-hostable messenger. Each names ATT&CK technique(s), expected artifact, and log sources that **should** exist for a future live hunt.

| ID | Hypothesis (specific / testable / bounded) | ATT&CK | Expected artifact | Log / metric sources (should exist) |
|----|--------------------------------------------|--------|-------------------|-------------------------------------|
| **H1** | In any 5-minute window, a single source IP or opaque client key stores >N messages via `POST /api/v1/messages` without PoW or rate-limit rejection (abuse of unauthenticated relay). | T1498 / T1499 | Burst of `201` without matching `429`; disk/TTL pressure | REST access log; `sc_messages_stored_total`; `rate_limits` table; PoW verify events |
| **H2** | Recovery vault fragments are retrieved without a verified guardian credential (`GET /api/v1/recovery/vault/{id}` succeeds after create with only a non-empty create-time token). | T1552 / T1530 | Retrieve without auth challenge; token not bound to vault | Recovery audit events; 401/403 rates; vault create/take counters |
| **H3** | Unauthenticated `POST /federation/v1/handshake` with `dpa_accepted=true` inserts arbitrary `peer_server` into `node_status` (peer reputation poisoning). | T1190 / T1565.001 | Handshake `200` from non-allowlisted peers; reputation=1.0 writes | `sovereign_node::federation` debug; peer allowlist denials; mTLS peer CN |
| **H4** | Prekey bundles for a `sovereign_id` are overwritten by a third party (no proof-of-possession); or download rate exceeds 100/min without `429`. | T1550 / T1087 | Upload to victim ID without signature; missing 429 under load | Prekey upload/download counters; `rate_limits` buckets `up:`/`dl:`; signature verify fails |
| **H5** | Production log streams contain PIN, mnemonic, DB key hex, push tokens, or message plaintext (policy violation / credential exposure). | T1552.001 / T1005 | Secret substrings in `RUST_LOG` output | Node stdout/journald; CI log scrubbers; `security_nonleakage` tests |
| **H6** | Node starts with cleartext gRPC on a non-loopback bind (`gRPC plaintext` warn) while serving public traffic. | T1040 | `tracing` warn at startup; bind not `127.0.0.1` | Startup logs; `SOVEREIGN_GRPC_TLS_REQUIRE`; listen address metrics |
| **H7** | `RouteMessage` gRPC accepts unbounded onion-packet floods (≤4 KiB each) with no client auth or rate limit, filling `onion-route` swarm storage. | T1090.002 / T1499 | High accept rate; `onion-*` message_ids; no 429 analog | gRPC method metrics; store failures; packet size histogram |
| **H8** | Unauthenticated `POST /api/v1/devices/push` rebinds `device_id` → attacker `push_token` (wake notification hijack / DoS). | T1528 / T1098 | Register storms; device_id overwrite without auth | Push register counters; token fingerprint (8-char) only; wake send fails |

---

## 2. Execute — In-repo hunt results

No live SIEM/EDR. Execution = static analysis of handlers, DB helpers, tracing calls, tests, and Layer 3 ops docs.

### Coverage legend

| Status | Meaning |
|--------|---------|
| **Confirmed gap** | Attack path feasible in code; detection/telemetry insufficient or absent |
| **Partial coverage** | Some control or log exists; incomplete for hunt confirmation |
| **Covered** | Control + evidence path adequate for the hypothesis (or negative result with high confidence) |

---

### Hunt H1 — Unauthenticated message store flood

**Hypothesis:** Adversary floods `POST /api/v1/messages` without PoW/rate limits.

**Query analog (would run in SIEM):**
```spl
index=sovereign_node sourcetype=access
  method=POST uri_path="/api/v1/messages" status=201
| bin _time span=5m
| stats count by src_ip, _time
| where count > 200
```

**Evidence in-repo:**
- `server/src/api/messages.rs` — `store` accepts any well-formed body; **no** `rate_allow`, **no** PoW verify, **no** auth.
- `Db::rate_allow` exists (`server/src/db.rs`) but is **only** wired from `api/prekeys.rs`.
- Server crate: **zero** `pow` / `verify_pow` references.
- Client antispam (`sovereign-crypto::antispam`, FEAT-010) is local-only; FEAT-010 explicitly defers network/server enforcement.
- Planned metrics (`sc_messages_stored_total`) documented in `_config/capacity-instrumentation-plan.md` / `deployment.md` — **not implemented** as Prometheus exporters in `server/src`.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H1-1 | `api/messages.rs` | Design finding | Unauthenticated ciphertext store |
| H1-2 | Server PoW | Absent | Client PoW never enforced on node |
| H1-3 | Metrics | Gap | No `sc_messages_*` code path |

**Coverage: Confirmed gap**

**Act:** Not live-malicious (design). Treat as high-priority detection + control backlog item.

---

### Hunt H2 — Recovery vault unauthorized retrieval

**Hypothesis:** Vault retrieve lacks guardian auth binding.

**Query analog:**
```kql
RecoveryAudit
| where TimeGenerated > ago(7d)
| where Action in ("vault_create","vault_take")
| summarize creates=countif(Action=="vault_create"), takes=countif(Action=="vault_take")
    by VaultId, bin(TimeGenerated, 1h)
| where takes > 0 and creates == 0  // orphan takes / race
```

**Evidence in-repo:**
- `create`: rejects empty `guardian_token` only (`StatusCode::UNAUTHORIZED`); token **not persisted**.
- `retrieve` / `Db::take_vault`: **no** token parameter; knowledge of `vault_id` is sufficient.
- No recovery audit events emitted (no `tracing` on create/take).
- Crypto vault TTL (24h) and sealed fragments mitigate content exposure somewhat; **authorization** still open.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H2-1 | `api/recovery.rs` | Design finding | Token check is non-empty gate on create only |
| H2-2 | Audit trail | Absent | Cannot hunt takes vs creates in logs |

**Coverage: Confirmed gap**

---

### Hunt H3 — Federation handshake / reputation poisoning

**Hypothesis:** Anyone can handshake and poison `node_status`.

**Query analog:**
```spl
index=sovereign_node target=sovereign_node::federation "inbound handshake accepted"
| stats count by src_ip
| where count > 5
```

**Evidence in-repo:**
- `handshake` requires `federation.enabled`, non-empty `peer_server`, `dpa_accepted=true` — then `put_node_status(..., 1.0, true)`.
- Debug log: `"inbound handshake accepted"` — **no** peer identity, **no** allowlist check against `config.federation.peers`.
- Outbound client logs URL + byte lengths only (privacy-correct); inbound lacks authz metrics.
- Layer 3 (`security.md`) expects mTLS for node-to-node; FEAT-048 notes mTLS may be phased; REST federation is flag + DPA boolean only.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H3-1 | `api/federation.rs` handshake | Design finding | No peer auth |
| H3-2 | Debug logging | Partial | Event exists at `debug` only; easy to miss in default `info` |

**Coverage: Confirmed gap** (control); **Partial** (detectability if `RUST_LOG` includes federation debug)

---

### Hunt H4 — Prekey overwrite / enumeration

**Hypothesis:** Third party overwrites prekeys; or rate limit fails.

**Query analog:**
```spl
index=sovereign_node (uri_path="/api/v1/prekeys/upload" OR uri_path="/api/v1/prekeys/*")
| stats count by status, uri_path
| where status=429 OR status=201
```

**Evidence in-repo:**
- Upload/download call `rate_allow` at **100 req/min per bucket** (`up:{sovereign_id}`, `dl:{sovereign_id}`).
- Bucket is **sovereign_id**, not source IP — attacker can rotate IDs to bypass; victim ID upload not signature-bound.
- Bundle schema check only (`identity_key`, `signed_pre_keys` present); **no** server-side SPK signature / PoP verify (comment: client verifies).
- Unit path for rate limit covered in `db.rs` tests.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H4-1 | Rate limit | Partial | Exists; wrong keying for abuse; no emit of 429 metrics |
| H4-2 | Authz / PoP | Gap | Overwrite possible |
| H4-3 | Access logs | Gap | No structured REST access layer (`TraceLayer` absent) |

**Coverage: Partial coverage**

---

### Hunt H5 — Secret material in logs

**Hypothesis:** Secrets appear in production logging paths.

**Query analog:**
```spl
index=sovereign_node
| regex _raw="(SOVEREIGN_DB_KEY_HEX|mnemonic|BIP39|push_token|BEGIN (RSA |EC )?PRIVATE KEY)"
```

**Evidence in-repo:**
- `Identity`, `SealedIdentity`, `RecoveryShare` implement `[redacted]` Debug (`sovereign-crypto`).
- Tests: `crates/sovereign-crypto/tests/security_nonleakage.rs`.
- Push: mock truncates token to 8-char fingerprint; REST comment “Never log push_token”; FCM mock uses `"token": "<redacted>"`.
- Federation/IPFS debug: URL + byte lengths only.
- `apply_sqlcipher_key` / gRPC PEM load: comments forbid logging keys; no `tracing` of key material found.
- Grep of server handlers: no `info!`/`debug!` of ciphertext bodies, PINs, or tokens.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H5-1 | Crypto Debug + tests | Benign / negative | No secret logging in reviewed paths |
| H5-2 | Live log pipeline | N/A | No SIEM; ops must still scrub journald |

**Coverage: Covered** (code-path negative result; High confidence for reviewed crates/server)

**Negative-result note:** Within server + sovereign-crypto/storage/network logging call sites reviewed on 2026-10-14, no malicious or accidental secret-logging pattern was found. Residual risk: operator mis-set `RUST_LOG=trace` plus future `Debug` on new types; CI should keep `security_nonleakage` green.

---

### Hunt H6 — Cleartext gRPC on public bind

**Hypothesis:** Node serves plaintext gRPC outside loopback.

**Query analog:**
```spl
index=sovereign_node "gRPC plaintext"
| join type=left listen_addr
| where listen_addr != "127.0.0.1*" AND listen_addr != "[::1]*"
```

**Evidence in-repo:**
- `grpc::serve` emits `tracing::warn!(..., "gRPC plaintext — dev/loopback only; ...")` when TLS material is `None`.
- `SOVEREIGN_GRPC_TLS_REQUIRE=true` refuses start without cert/key (`config.rs`).
- Default compose/docs still allow plaintext for local lab; no runtime check that bind is loopback when TLS off.
- Detectable **if** startup logs are collected — good hunt signal already in code.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H6-1 | Startup warn | Partial | Signal exists; no metric/alert rule; no loopback enforce |
| H6-2 | mTLS | Gap vs ADR | Server TLS identity only; client certs not required |

**Coverage: Partial coverage**

---

### Hunt H7 — Onion / gRPC RouteMessage flood

**Hypothesis:** Unauthenticated onion packet spam fills storage.

**Query analog:**
```spl
index=sovereign_node grpc_method=RouteMessage accepted=true
| bin _time span=1m
| stats count avg(packet_len) by peer
| where count > 100
```

**Evidence in-repo:**
- `route_message`: validates empty / `>4096` only; stores under `onion-route` with 1h TTL; **no** auth, **no** rate limit, **no** metrics.
- Packet prefix used in `message_id` (`onion-{hex8}`) — collisions overwrite via `INSERT OR REPLACE`.
- Cover traffic / onion crypto live in `sovereign-network` (client-side); server is opaque blob store.
- No gRPC interceptor logging method counts.

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H7-1 | `grpc.rs` RouteMessage | Design finding | Unauthenticated accept |
| H7-2 | Telemetry | Absent | Cannot hunt without adding counters |

**Coverage: Confirmed gap**

---

### Hunt H8 — Push registration hijack

**Hypothesis:** Attacker rebinds device push tokens.

**Query analog:**
```spl
index=sovereign_node uri_path="/api/v1/devices/push" status=200
| stats dc(token_fp) as tokens, count by device_id
| where tokens > 3 OR count > 20
```

**Evidence in-repo:**
- `api/push.rs` register: no auth, no rate limit; explicitly avoids logging raw token (good).
- `PushDirectory::register` replaces mapping for `device_id`.
- Wake-only payload validation + forbidden keys (ADR-003) — content privacy OK; **registration authz** open.
- Mock records truncated fingerprint — useful if register events were audited (they are not at info).

| Hit ID | Resource | Outcome | Notes |
|--------|----------|---------|-------|
| H8-1 | Push register | Design finding | Unauthenticated rebind |
| H8-2 | Token logging | Covered | Negative: no full token in logs |

**Coverage: Confirmed gap** (authz); token secrecy **Covered**

---

## 3. Act — Outcome summary

| Hypothesis | Coverage | Act disposition |
|------------|----------|-----------------|
| H1 Message flood | **Confirmed gap** | Backlog: server rate limit + PoW verify + metrics |
| H2 Vault retrieve | **Confirmed gap** | Backlog: bind guardian secret; audit create/take |
| H3 Federation poison | **Confirmed gap** | Backlog: allowlist + mTLS; promote handshake to info audit |
| H4 Prekey overwrite | **Partial** | Backlog: PoP/signature; IP+ID rate keys; access logs |
| H5 Secrets in logs | **Covered** | Negative result filed; keep nonleakage tests |
| H6 Cleartext gRPC | **Partial** | Alert on plaintext warn + non-loopback; default require TLS |
| H7 Onion flood | **Confirmed gap** | Backlog: gRPC rate limit + method metrics |
| H8 Push rebind | **Confirmed gap** | Backlog: signed device register + rate limit |

No confirmed **live** malicious activity (no production telemetry in scope). Findings are **control / detection gaps** and one **strong negative** (H5).

**Confidence:** High for code-path conclusions; N/A for temporal IOC hunts without operator logs.

---

## 4. Knowledge artifacts

### 4.1 Proposed detection rules (Sigma-style / pseudo-query)

#### Rule R1 — Message store burst without 429

```yaml
title: SovereignChat Unauthenticated Message Store Burst
id: sc-hunt-h1-message-flood
status: experimental
level: high
tags:
  - attack.t1499
  - sovereignchat.relay
logsource:
  product: sovereign-node
  service: rest-access  # TO BE ADDED
detection:
  selection:
    http.method: POST
    http.path: /api/v1/messages
    http.status: 201
  timeframe: 5m
  condition: selection | count() by src_ip > 200
falsepositives:
  - Lab load harness (FEAT-053) — allowlist test nets
actions:
  - Also alert if sc_messages_stored_total rate >> baseline with zero 429s
```

#### Rule R2 — Recovery vault take without prior authenticated create

```yaml
title: Recovery Vault Take Missing Guardian Auth Event
id: sc-hunt-h2-vault-take
status: experimental
level: critical
tags:
  - attack.t1552
logsource:
  product: sovereign-node
  service: recovery-audit  # TO BE ADDED
detection:
  selection_take:
    event: vault_take
  filter_auth:
    guardian_auth: success
  condition: selection_take and not filter_auth
```

#### Rule R3 — Federation handshake from non-allowlisted peer

```yaml
title: Federation Handshake Outside Peer Allowlist
id: sc-hunt-h3-fed-handshake
status: experimental
level: high
tags:
  - attack.t1190
logsource:
  product: sovereign-node
  service: federation
detection:
  selection:
    event: inbound_handshake_accepted
  filter:
    peer_in_allowlist: true
  condition: selection and not filter
```

#### Rule R4 — Prekey upload storm / overwrite

```yaml
title: Prekey Upload Storm or Cross-Client Overwrite
id: sc-hunt-h4-prekey
status: experimental
level: medium
tags:
  - attack.t1550
logsource:
  product: sovereign-node
  service: rest-access
detection:
  selection:
    http.path|startswith: /api/v1/prekeys
    http.method: POST
  timeframe: 1m
  condition: selection | count() by sovereign_id > 20
---
# Companion: missing 429 under synthetic load implies rate_allow bypass
```

#### Rule R5 — Secret patterns in node logs

```yaml
title: SovereignChat Secret Material in Logs
id: sc-hunt-h5-secret-log
status: stable
level: critical
tags:
  - attack.t1552.001
logsource:
  product: sovereign-node
  category: logfile
detection:
  selection:
    message|re: '(SOVEREIGN_DB_KEY_HEX\s*=\s*[0-9a-fA-F]{64}|BEGIN [A-Z0-9 ]*PRIVATE KEY|push_token["\']?\s*[:=]\s*["\'][^"\']{20,})'
  condition: selection
falsepositives:
  - None expected — fail closed
```

#### Rule R6 — Cleartext gRPC startup on public interface

```yaml
title: gRPC Plaintext Listen on Non-Loopback
id: sc-hunt-h6-grpc-plaintext
status: experimental
level: high
tags:
  - attack.t1040
logsource:
  product: sovereign-node
  service: startup
detection:
  selection:
    message|contains: 'gRPC plaintext'
  filter_loopback:
    bind_addr|startswith:
      - '127.0.0.1'
      - '[::1]'
  condition: selection and not filter_loopback
```

#### Rule R7 — Onion RouteMessage accept flood

```yaml
title: Onion RouteMessage Accept Flood
id: sc-hunt-h7-onion-flood
status: experimental
level: high
tags:
  - attack.t1090.002
logsource:
  product: sovereign-node
  service: grpc-metrics  # TO BE ADDED
detection:
  selection:
    grpc.method: RouteMessage
    accepted: true
  timeframe: 1m
  condition: selection | count() by peer > 100
```

#### Rule R8 — Push device_id token churn

```yaml
title: Push Token Rebind Churn
id: sc-hunt-h8-push-rebind
status: experimental
level: medium
tags:
  - attack.t1528
logsource:
  product: sovereign-node
  service: push-audit  # TO BE ADDED
detection:
  selection:
    event: push_register
  timeframe: 1h
  condition: selection | count_distinct(token_fp) by device_id > 3
```

### 4.2 Coverage gaps backlog

| Priority | Gap ID | Description | Hypothesis | Suggested fix |
|----------|--------|-------------|------------|---------------|
| P0 | G-01 | No structured REST/gRPC access audit log (method, path, status, src, bytes — no bodies) | H1–H4, H7–H8 | Add `tower_http::trace` / tonic interceptor; JSON logs |
| P0 | G-02 | Message + federation relay + onion store lack server rate limits & PoW verify | H1, H3, H7 | Reuse `Db::rate_allow` + verify client PoW field |
| P0 | G-03 | Recovery `guardian_token` not stored/verified on take | H2 | Hash token at create; require on retrieve; audit events |
| P1 | G-04 | Federation handshake not bound to allowlist / mTLS | H3 | Require peer ∈ config; mTLS CN match |
| P1 | G-05 | Prekey upload lacks proof-of-possession | H4 | Require signature over bundle by identity key |
| P1 | G-06 | Planned `sc_*` Prometheus metrics not implemented in server | All | Export counters from capacity plan |
| P1 | G-07 | Push register unauthenticated | H8 | Device-signed register; rate limit by IP+device |
| P2 | G-08 | Handshake/federation events only at `debug` | H3 | Promote security-relevant accepts/rejects to `info` audit |
| P2 | G-09 | Plaintext gRPC allowed without loopback check | H6 | Fail closed if `!tls && !loopback` |
| P2 | G-10 | Rate limit buckets keyed by sovereign_id not network source | H4 | Composite bucket `ip+id` |
| P3 | G-11 | No SIEM content pack / Sigma repo for operators | Knowledge | Publish rules from §4.1 into `docs/` or `_config/` when FEAT lands |

### 4.3 Negative-result documentation

| Hunt | Window | Scope | Conclusion |
|------|--------|-------|------------|
| H5 Secret logging | Code as of 2026-10-14 | `server/src/**`, `crates/sovereign-crypto` Debug/tests, push/federation/ipfs tracing | **No secret-logging code paths found.** Confidence: High. |
| H5 Companion | Tests | `security_nonleakage.rs`, seal/shamir/identity Debug tests | **Passing design intent** for redaction. |
| Live IOC hunt | N/A | Production SIEM/EDR | **Not executed** (unauthorized / unavailable). Do not interpret as “environment clean.” |

### 4.4 Artifacts checklist

- [x] Detection rules drafted (R1–R8 above)
- [x] Coverage gap backlog (G-01–G-11)
- [x] Negative-result notes (H5)
- [ ] Detection rules added to shipping SIEM content (blocked on G-01/G-06)
- [ ] Live re-hunt after instrumentation lands

---

## 5. Recommended follow-up

1. **Instrumentation first (G-01, G-06):** without access logs and `sc_*` counters, PEAK Execute cannot graduate from design review to temporal hunting.
2. **Close P0 authz gaps (G-02, G-03)** before public self-host marketing claims “production hardened.”
3. **Graduate R5 + R6** immediately once journald/Docker logs are collected — they need no new app fields.
4. **Re-run hunts H1/H7/H8** in an authorized lab compose after rate limits land; file FEAT/TASK via `stages/01_spec` per ICM.
5. Cross-link external review: `_config/security-review-scope-pack.md` themes 2–3 align with H1–H4, H7.

---

## Appendix A — PEAK per-hunt cards (compact)

### Hunt name: Message relay flood (H1)
- **Hypothesis:** 5m bursts of unauthenticated `POST /api/v1/messages` without 429/PoW.
- **Date range:** Design review 2026-10-14 (no live window).
- **Methodology:** Technique pivot T1499; code + FEAT-010.
- **Conclusion:** Confirmed gap — High confidence.
- **Artifacts:** R1, G-01, G-02.

### Hunt name: Recovery vault authz (H2)
- **Hypothesis:** Vault take without verified guardian credential.
- **Conclusion:** Confirmed gap — High confidence.
- **Artifacts:** R2, G-03.

### Hunt name: Federation peer poison (H3)
- **Hypothesis:** Handshake writes reputation for arbitrary peers.
- **Conclusion:** Confirmed gap — High confidence.
- **Artifacts:** R3, G-04, G-08.

### Hunt name: Prekey poison / enum (H4)
- **Hypothesis:** Overwrite without PoP; rate-limit evasion.
- **Conclusion:** Partial coverage — Medium–High confidence.
- **Artifacts:** R4, G-05, G-10.

### Hunt name: Secret log exposure (H5)
- **Hypothesis:** Secrets in node logs.
- **Conclusion:** All benign / negative in-repo — High confidence.
- **Artifacts:** R5 (preventive), negative-result §4.3.

### Hunt name: Cleartext gRPC (H6)
- **Hypothesis:** Plaintext gRPC on public bind.
- **Conclusion:** Partial coverage — High confidence.
- **Artifacts:** R6, G-09.

### Hunt name: Onion gRPC flood (H7)
- **Hypothesis:** Unauthenticated RouteMessage spam.
- **Conclusion:** Confirmed gap — High confidence.
- **Artifacts:** R7, G-02, G-06.

### Hunt name: Push token rebind (H8)
- **Hypothesis:** Unauthenticated device push rebind.
- **Conclusion:** Confirmed gap (authz) / Covered (token non-logging) — High confidence.
- **Artifacts:** R8, G-07.

---

## Appendix B — Sources consulted (ICM Layer 3 + code)

- `_config/architecture.md`, `security.md`, `crypto-security.md`, `project-overview.md`
- `_config/deployment.md`, `capacity-instrumentation-plan.md`, `security-review-scope-pack.md`
- `_config/features/FEAT-010-antispam-rate-limit.md`, `phases/02_PHASE_2_NETWORK_ROUTING.md`
- `server/src/{main,grpc,db,push,api/*}.rs`
- `crates/sovereign-{crypto,network,protocol,storage}` logging / antispam surfaces

*End of threat hunt package.*
