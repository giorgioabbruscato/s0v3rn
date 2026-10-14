# Privacy Engineering Audit / Implementation Report

## Scope: SovereignChat (`s0v3rn`) — self-hostable E2EE messenger (crates/, server/, mobile/, desktop/, web/)

## Regulation context: GDPR + Swiss FADP (primary by design); CCPA/CPRA-relevant technical controls (secondary)

## Date: 2026-10-14

**Auditor note:** This is a technical privacy-controls audit against the privacy-engineering skill practices. **Final compliance determinations require legal / privacy counsel** (tracked as [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)). Engineering packs under `_config/legal/` and `_config/gdpr-fadp-ops.md` are inputs, not sign-off.

**Method:** ICM Layer 1–3 load (`CONTEXT.md` → `stages/03_verify` + privacy Layer 3 under `_config/`) + code review of `server/`, `crates/`, `mobile/`, `desktop/`, `web/` + greps for PII fields, analytics SDKs, retention/deletion, consent, sub-processors, logging.

**Product posture (strengths):** No email/phone account directory; E2EE ciphertext-only node store; wake-only push (ADR-003); no analytics/Sentry/crashlytics SDKs in app manifests; SQLCipher at rest; hourly TTL purge for messages + recovery vaults; federation handshake requires `dpa_accepted`; FEAT-063 legal/DPIA engineering pack present.

---

### Data inventory

| Data store | Classification | Categories of PI | Lawful basis (engineering view — counsel TBD) | Retention |
|------------|----------------|------------------|-----------------------------------------------|-----------|
| Client OS keystore / sealed identity (`mobile/`, `desktop/`) | **Sensitive personal** (identity keys; unlock material) / controller on device | Sealed identity blob, PIN-gated keys; BIP-39 mnemonic if user exports | Contract (provide identity) / user control | User-controlled; device wipe / revoke |
| Client conversation store (`mobile/lib/chat/conversation_store.dart` — currently memory/CI) | **Sensitive personal** (message content on device after decrypt) | Local plaintext/previews, peer `Sov_` IDs, contact labels | Contract | Until user clears / app uninstall (prod persistence path still Wave A) |
| Client mute/block/report (`mute_block_store.dart`) | **Personal** (pseudonymous) | Opaque peer IDs, conversation IDs, local spam report timestamps | Legitimate interest (safety) / Contract | Local until cleared; reports not designed to carry plaintext |
| Node DB `messages` (`server/src/db.rs`) | **Personal** (communications metadata + ciphertext); content unreadable to operator | `message_id`, `swarm_id`, ciphertext blob, `expires_at`, delivered flag | Contract (relay) — Phase 4 table says Consent (inconsistent) | Default API TTL 24h; configurable; hourly `cleanup_expired` |
| Node DB `prekeys` / `used_opks` | **Personal** (pseudonymous crypto identity material) | `sovereign_id`, sealed prekey bundle, OPK consumption | Contract (session setup) | Until replaced; **no TTL purge in `cleanup_expired`** |
| Node DB `swarm_assign` | **Personal** (routing / home binding) | `sovereign_id`, `nodes_json`, epoch | Contract | Until rotated/replaced; **no TTL purge** |
| Node DB `recovery_vaults` | **Sensitive personal** (recovery material, sealed) | Sealed fragment blob, vault id | Consent / Contract (recovery) | Hard ≤24h + delete-on-retrieve |
| Node DB `node_status` / federation peers | **Internal** (may become Personal if peer URLs identify natural persons) | Peer server id/URL, reputation | Legitimate interest (federation integrity) | Until deregistration (policy soft) |
| Node DB `rate_limits` | **Personal** if bucket is IP; **Personal** if `sovereign_id` | Bucket string (`up:`/`dl:` + sovereign_id in prekeys API; tests use `ip:`) | Legitimate interest (abuse prevention) | Windowed counters; rows not explicitly aged out beyond window rewrite |
| In-memory `PushDirectory` (`server/src/push.rs`) | **Personal** (device identifier) | `device_id`, push token (FCM/APNs), provider | Consent (notifications) + Contract | Process lifetime only today; **no unregister / TTL API** |
| FCM / APNs (stubs — soft gap for live lab) | **Personal** at provider | Opaque wake payload + device push token | Consent; provider as sub-processor when live | Provider policy; wake-only payload design |
| IPFS / Kubo Large-tier (`sovereign-storage` stub + live client) | **Personal** (ciphertext + CID linkability) | Encrypted chunks / CIDs | Contract | Stub TTL 24h; live pin/rm path (FEAT-049); pin TTL gaps documented |
| Federation peer nodes | **Personal** (ciphertext + lookup metadata) | Ciphertext, `sovereign_id` in lookup responses | Contract / DPA between peers (`dpa_accepted` flag) | Peer TTL/policy (relay default 3600s in code) |
| Operator logs (`tracing`) | **Internal** by policy; risk of Personal if misconfigured | Counters, byte lengths, HTTP status, peer URL host — **forbidden:** PIN, mnemonic, sealed hex, plaintext, contact lists, full push tokens | Legitimate interest (ops) | Operator-defined; no central telemetry by default |
| GitHub / CI artifacts | **Internal** / public repo | No production secrets/PII in packs (policy) | N/A (dev) | Repo retention |
| Analytics / crash / ads SDKs | **N/A — not present** | — | — | Grep: no Sentry, Mixpanel, Segment, Firebase Analytics, PostHog, GA, Crashlytics in app deps |

**Classification caveat:** Project docs often say “no PII.” Under GDPR, persistent pseudonyms (`Sov_…`, device/push tokens, swarm ids linkable over time) and communications metadata are typically **personal data**. Treat “no phone/email directory” as accurate; treat “zero personal data” as **overclaim** pending counsel.

---

### Findings

| ID | Severity | Practice | Issue | Disposition |
|----|----------|----------|-------|-------------|
| PRIV-001 | **High** | DSAR pipeline | Phase 4 specifies `GET /user/data`, `POST /data/portability`, `POST /consent/withdraw`; **none exist** in `server/src/api/`. Access/portability are documented as client mnemonic/sealed export only; no authenticated operator-side export of rows keyed by `sovereign_id`. | **Deferred** — release blocker for any **hosted** public beta claiming Art. 15/20 operator completeness; self-host docs must not claim JSON account export until implemented or explicitly scoped as client-only. Owner: server/privacy eng. Revisit before hosted beta. |
| PRIV-002 | **High** | DSAR / minimization | Erasure fan-out incomplete: `DELETE /api/v1/messages/{id}` deletes one message; `cleanup_expired` only purges messages + recovery vaults. **No API** to delete `prekeys`, `used_opks`, `swarm_assign`, or push registrations for a subject. Push tokens sit in memory with register-only. | **Deferred** — implement `DELETE`/erase-by-`sovereign_id` (+ device unregister) with authz model that does not create a central PII registry. Owner: server eng. Gate: hosted beta / store “delete my data” claims. |
| PRIV-003 | **High** | Lawful basis / transparency | `_config/project-overview.md` marks GDPR/FADP/portability/erasure as “✅ By Design / ✅ JSON Export” while counsel [#8] is open and DSAR APIs are incomplete. Risk of misleading users/operators. | **Deferred** — align public claims with retention-deletion-export claims matrix + counsel; downgrade overview checkmarks until signed off. Owner: docs + counsel. |
| PRIV-004 | **Medium** | Data classification | Inventory/classification incomplete in runtime docs: Phase 4 schema still lists `ip_address_hash` (not implemented — good), but living inventory does not classify push tokens / `Sov_` ids / ciphertext metadata as Personal. Success metric “PII stored = Zero bytes” conflicts with GDPR personal-data definition. | **Deferred** — publish operator data-map (extend DPIA table) with explicit Personal vs Sensitive vs Internal; stop “zero PII bytes” wording. Owner: privacy eng. |
| PRIV-005 | **Medium** | Consent management | No consent record store (purpose, timestamp, text version, grant/deny, revocation). OS notification permission ≠ Art. 7 record. Federation `dpa_accepted` is a peer boolean only. Cookie consent N/A (web has no trackers). | **Accepted Risk** *(self-host, no marketing/analytics)* — **Why:** no non-essential tracking today. **Compensating:** no analytics SDKs; wake-only push; operator privacy notice required for public nodes. **Re-evaluation trigger:** any telemetry, hosted accounts, ads, email waitlists, or cookie-based web analytics. Legal sign-off still required for hosted notice language. |
| PRIV-006 | **Medium** | Vendors / sub-processors | Live FCM/APNs are soft-gap stubs but architecture will send device tokens to Google/Apple. IPFS Kubo is operator-run. No published sub-processor list / DPA checklist in-repo for hosted beta. GitHub holds source/CI only. | **Deferred** — before enabling live push or project-hosted nodes: DPA inventory, SCCs/adequacy check, deletion/token-invalidate path, user-facing sub-processor list. Owner: ops + counsel. |
| PRIV-007 | **Medium** | Breach notification | `_config/beta/support-incident-triage.md` covers S1–S4 ops but **no GDPR Art. 33 72-hour clock**, no “when awareness starts,” no personal-data scoping checklist (which tables/fields/subjects), no authority/user notification hooks. | **Deferred** — add privacy-breach appendix: detection → awareness timestamp → scope queries → counsel escalate → 72h tracker. Owner: ops/SRE + counsel. |
| PRIV-008 | **Medium** | Data minimization / retention | Prekeys, used OPKs, swarm assignments, and rate-limit rows are not covered by hourly TTL cleanup. Long-lived `sovereign_id` bindings increase linkability and DSAR surface. | **Deferred** — add retention jobs (e.g. SPK 7d per Phase 4 intent; unused prekey GC; rate_limit vacuum). Owner: server eng. |
| PRIV-009 | **Medium** | DSAR / security of processing | Message delete/retrieve/store have **no subject authentication** — knowledge of `message_id`/`swarm_id` is sufficient. Undermines integrity of erasure and access controls for operator DSARs. | **Deferred** — bind mutations to proof-of-possession of identity / capability tokens without storing extra PII. Owner: protocol/server. |
| PRIV-010 | **Low** | DSAR (backups) | DB backup/restore discussed (SQLCipher file copy) but **no documented re-delete-on-restore** procedure for previously erased ciphertext rows. | **Deferred** — operator runbook: backup TTL, restore checklist, re-apply erasure log. Owner: ops docs. |
| PRIV-011 | **Low** | Lawful basis | Inconsistent bases across docs: Phase 4 messages “Consent”; ops/DPIA emphasize Contract/processor + client controller. No `data_processing_log` / RoPA automation. | **Deferred** — counsel chooses bases; engineering mirrors in DPIA + ops only. Owner: counsel → docs. |
| PRIV-012 | **Low** | DPIA inputs | FEAT-063 DPIA/processing records exist and are dry-runnable; counsel checklist unchecked; no machine-readable data-flow diagram linked from DPIA to live schema. | **Accepted Risk** *(engineering pack Done)* — **Why:** pack sufficient for counsel start. **Compensating:** `dpia-processing-records.md` + claims matrix. **Re-evaluation trigger:** hosted beta launch, new sub-processors, or systematic monitoring features. |

**Positive controls (not findings):** E2EE dumb-node design; ADR-003 wake-only push with forbidden preview keys + tests; no analytics SDKs in `mobile/pubspec.yaml` / `web/package.json`; federation log redaction targets; recovery vault 24h hard TTL; `scripts/legal_pack_dry_run.sh`; store privacy nutrition draft (no contact info collected).

---

### Findings by practice (narrative)

#### 1. Data classification
Documented “no PII” culture is strong for **direct identifiers** (email/phone/legal name) but weak for **GDPR personal data** (pseudonyms, device tokens, metadata). Recommend a single classification table in ops docs matching the inventory above.

#### 2. Data minimization
Strong: no account PII directory; ciphertext-only messages; wake-only push; rate limits keyed by `sovereign_id` (not raw IP) in prekeys API; no analytics identify calls. Gaps: long-lived prekey/swarm rows; push register without unregister; Phase 4 `ip_address_hash` leftover in historical phase doc (not in live schema — avoid implementing unless truncated/hashed with short TTL).

#### 3. Lawful basis
Engineering roles (user controller / operator processor) are sketched in `gdpr-fadp-ops.md` and DPIA pack. Bases conflict across Phase 4 vs ops. No processing-activity log for DSAR disclosure. Counsel must finalize before public hosted offering.

#### 4. Consent management
**State: missing** for Art. 7-style records (acceptable while no marketing/telemetry — see PRIV-005). Notification OS permission and federation `dpa_accepted` are not full consent records. Web emergency client has no cookies/trackers → no CMP required today.

#### 5. DSAR pipeline
Partial by design (client-side identity export) but **not** matching Phase 4 GDPR API table or project-overview “JSON Export ✅”. Deletion is message-TTL + per-id delete only. See checklist below.

#### 6. Vendors / sub-processors
No ad/analytics vendors in code. Future/optional: Google FCM, Apple APNs, operator IPFS, federated peers, hosting provider. DPA/`dpa_accepted` exists for federation peers only.

#### 7. Breach notification hooks
Ops triage exists; **privacy-breach 72h path missing** (PRIV-007). Technical scoping would use SQLCipher DB tables listed in inventory + push directory + IPFS pins.

#### 8. DPIA inputs
Present under `_config/legal/dpia-processing-records.md` (categories, locations, retention, risks). Sufficient engineering input; counsel incomplete.

---

### DSAR pipeline status

- [ ] **Access** — implemented and tested end-to-end  
  *Partial:* client can export mnemonic / sealed identity; **no** authenticated node export of all rows for a `sovereign_id`. Phase 4 `GET /user/data` absent.
- [ ] **Deletion** — implemented with full fan-out (DBs, caches, search, analytics, vendors)  
  *Partial:* message delete + TTL + vault expiry; **missing** prekeys/swarm/OPKs/push/IPFS pin fan-out; no analytics vendors to fan out to.
- [ ] **Portability** — implemented in machine-readable format  
  *Partial:* BIP-39 mnemonic + sealed blobs (user-provided/controller data); **no** `POST /data/portability` JSON of node-held ciphertext metadata.
- [ ] **Rectification** — self-service path exists  
  *N/A / weak:* no mutable profile PII; contacts/labels are local — no server rectification API (acceptable if documented).
- [ ] **Objection / opt-out** — honored in all processing paths  
  *Partial:* mute/block local; notification permission deny → polling; **no** CCPA “Do Not Sell/Share” surface (no sale today); no marketing opt-out store.

**Checklist result: 0/5 fully complete; 4/5 partial; rectification N/A if no server profile fields.**

---

### Vendor / sub-processor inventory

| Vendor | Purpose | Data shared | DPA | Deletion path | Data residency |
|--------|---------|-------------|-----|---------------|----------------|
| *(None in default build)* | — | Repo default: no telemetry | N/A | N/A | N/A |
| Google FCM *(planned / stub)* | Mobile wake push | Device push token + wake-only data payload | **Not in repo** | Token invalidate / unregister **not implemented**; provider APIs TBD | Provider regions (typically multi-region) |
| Apple APNs *(planned / stub)* | Mobile wake push | Device push token + wake-only payload | **Not in repo** | Same as FCM | Apple regions |
| Operator-chosen VPS / host | Run `sovereign-node` | Ciphertext DB, TLS connection IPs (network layer) | Operator responsibility | Disk wipe / TTL; backup policy TBD | Operator-chosen (docs prefer EU/CH for those users) |
| Kubo / IPFS peer *(optional live)* | Large-tier ciphertext | Encrypted blobs / CIDs | Operator-run | `pin/rm` / delete API (FEAT-049); TTL gaps documented | Operator peer location |
| Federated peer nodes | Relay / lookup | Ciphertext; `sovereign_id` in lookup | `dpa_accepted` handshake flag only (not a legal DPA) | Peer TTL / manual | Peer-chosen |
| GitHub | Source + CI | No end-user message PI by design | GitHub DPA (org) | N/A for product DSAR | GitHub infra |
| OS push / notification services (desktop) | Local notifications | Local decrypt only (ADR-003) | OS terms | OS settings | On device |

---

### Consent records (if applicable)

**State: missing** (application-level Art. 7 records).

| Field | Present? |
|-------|----------|
| User / device id | No dedicated consent store (push has `device_id` only) |
| Specific purpose | Not recorded |
| Timestamp | Not recorded |
| Consent text version | Not recorded |
| Source (UI / API) | Not recorded |
| Granted / denied | OS notification permission only (platform) |
| Revocation timestamp | Not recorded |

**Storage location:** N/A. Federation stores only `dpa_accepted: bool` on handshake request (ephemeral to request; peer status persisted without the flag).

**CCPA note:** No “sale” or cross-context behavioral advertising observed. If waitlists/email acquisition or ads are added, consent + opt-out records become mandatory engineering work (re-opens PRIV-005).

---

### Action items

Prioritized; owners are engineering/ops defaults — **counsel must co-own legal copy and acceptance of Accepted Risk**.

| Priority | ID | Action | Owner | Deadline / gate |
|----------|-----|--------|-------|-----------------|
| P0 | PRIV-003 | Rewrite compliance status in `project-overview.md` / README to match claims matrix; remove premature ✅ until counsel closes #8 | Docs + counsel | Before public hosted beta marketing |
| P0 | PRIV-001 / PRIV-002 | Define DSAR operator runbook + implement erase/export-by-proof-of-identity covering messages, prekeys, swarm, OPKs, push unregister, IPFS CIDs | Server eng | Blocker for hosted beta “GDPR export/delete” claims |
| P0 | PRIV-006 | Sub-processor list + DPA/SCC checklist for FCM/APNs/hosting before live push or project-operated nodes | Ops + counsel | Before live push / hosted node |
| P1 | PRIV-007 | Add Art. 33/34 breach appendix to incident triage (72h clock, awareness timestamp, scope SQL, escalation to #8) | Ops | Before public beta |
| P1 | PRIV-008 | Extend `cleanup_expired` (or jobs) for prekeys/swarm/rate_limits per Phase 4 retention intent | Server eng | Next privacy hardening sprint |
| P1 | PRIV-009 | Authenticate destructive/export APIs with capability / signature proofs | Protocol + server | With DSAR APIs |
| P1 | PRIV-004 | Publish classified data map for operators (Personal vs Sensitive); retire “zero bytes PII” success metric | Privacy eng | With counsel pass |
| P2 | PRIV-010 | Backup retention + re-delete-on-restore operator procedure | Ops docs | With deployment guide refresh |
| P2 | PRIV-011 | Harmonize lawful basis language across Phase 4 / ops / DPIA after counsel | Counsel → docs | #8 closeout |
| P2 | PRIV-005 | If any telemetry/marketing added: consent record schema + reject-equivalent UX | Mobile/web | Trigger-based |
| P2 | PRIV-012 | Keep DPIA pack current when schema/vendors change; counsel sign-off #8 | Maintainers + counsel | Ongoing |

---

### Disposition summary

| Disposition | Count | Notes |
|-------------|-------|-------|
| **Fixed** | 0 | Audit-only; no code changes in this deliverable |
| **Deferred** | 10 | PRIV-001–004, 006–011 |
| **Accepted Risk** | 2 | PRIV-005 (no CMP while no tracking), PRIV-012 (DPIA pack ready for counsel) |

Accepted-risk entries include why / compensating controls / re-evaluation triggers per owasp-audit disposition rules. **Legal sign-off recommended** before treating Accepted Risk as final for a hosted offering.

---

### Evidence index (non-exhaustive)

| Area | Evidence |
|------|----------|
| Schema / TTL | `server/src/db.rs` (`messages`, `prekeys`, `swarm_assign`, `recovery_vaults`, `cleanup_expired`) |
| APIs | `server/src/api/mod.rs`, `messages.rs`, `push.rs`, `federation.rs`, `prekeys.rs` |
| Push privacy | `server/src/push.rs`, ADR-003, `mobile/lib/push/push_registration.dart`, `mobile/test/push_privacy_test.dart` |
| No analytics SDKs | `mobile/pubspec.yaml`, `web/package.json` (react/vite only) |
| Legal pack | `_config/legal/*`, `_config/gdpr-fadp-ops.md`, FEAT/TASK-063 |
| Claims gap | `_config/phases/04_PHASE_4_SERVER_DATABASE.md` §4.5 vs live router; `_config/project-overview.md` Compliance table |
| Incident | `_config/beta/support-incident-triage.md` |

---

*End of report. Not a legal opinion.*
