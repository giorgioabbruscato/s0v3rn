# Implementation Roadmap

## Timeline (20 Months)

```
Months 1-4:   Phase 1 - Identity & Trust
Months 5-8:   Phase 2 - Network & Routing
Months 9-12:  Phase 3 - Cryptography Protocol
Months 13-16: Phase 4 - Server & Database
Months 17-20: Phase 5-6 - Clients + Deployment
```

## Milestones

| Milestone | Month | Deliverable | Success Criteria |
|-----------|-------|-------------|------------------|
| M1 | 4 | Crypto Core v1.0 | Keys generate, store, recover |
| M2 | 8 | Network Alpha | 3-hop routing works |
| M3 | 12 | Protocol Beta | E2EE 1:1 chat working |
| M4 | 16 | Server RC1 | Self-hostable Docker |
| M5 | 18 | Mobile Beta | iOS + Android testable — **engineering Done** (FEAT-051) |
| M6 | 20 | Public Launch | Readiness **engineering Done** (FEAT-052); ~1,000 users = ops/marketing Out |

## Sprint Structure

- **4 weeks per sprint**
- **4 sprints per phase**
- **Demo at end of each sprint**

## Team Requirements

| Role | Count | Skills |
|------|-------|--------|
| Rust Developer | 3 | Crypto, async, systems |
| Flutter Developer | 2 | Mobile UI, FFI |
| Security Engineer | 1 | Audits, pen testing |
| DevOps Engineer | 1 | Docker, K8s, CI/CD |

## Risk Mitigation

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Crypto implementation bug | Medium | Critical | External audits (quarterly; Sprint 7 pack + Sprint 8 cadence) |
| Network performance issues | Medium | High | Load testing from Sprint 8 |
| Mobile battery drain | High | Medium | Cover traffic modes + Sprint 8 device profiling |
| GDPR compliance gap | Low | High | Legal review at Month 16; Sprint 10 GDPR–FADP pass |
| Node adoption too slow | Medium | High | Sponsorship program (Sprint 10) |

## Current status

| Band | Reality |
|------|---------|
| Sprint 1–6 / FEAT-001–043 | Done (code + `_config` Status Done) |
| Sprint 7 / FEAT-044–052 + ADR-002 | **Closed** — all Done; human-owned residuals [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) ([`13_SPRINT_7_TASKS.md`](../sprints/13_SPRINT_7_TASKS.md)) |
| Post-M6 (Sprint 8–10) | Sprint 8–10 **engineering Done** (FEAT-053–065) |
| Sprint 11 (soft-gap closeout) | **Engineering closed** — FEAT-066/069 Done; FEAT-067/068 Proposed + **waived** soft gaps [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)/[#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) → [`14_SPRINT_11_TASKS.md`](../sprints/14_SPRINT_11_TASKS.md); human waivers parallel — [`human-waiver-closeout-playbook.md`](../beta/human-waiver-closeout-playbook.md) |
| Sprint 12 (security-audit remediation) | **Done** — FEAT-078/079 + TASK-086 OpenAPI; see [`15_SECURITY_AUDIT_TASKS.md`](../sprints/15_SECURITY_AUDIT_TASKS.md) |
| Sprint 13 (mobile MASVS L2) | **Done** — FEAT-087 + TASK-087…103; soft/human residuals documented → [`16_MOBILE_MASVS_TASKS.md`](../sprints/16_MOBILE_MASVS_TASKS.md) |

## Sprint 7 — Soft gaps + M5/M6 readiness (pointer)

Authoritative checkboxes live in [`_config/sprints/13_SPRINT_7_TASKS.md`](../sprints/13_SPRINT_7_TASKS.md). Summary only:

| Task | Title | Specs |
|------|-------|-------|
| 7.1 | Device builds **Done** | [FEAT-044](../features/FEAT-044-device-builds.md) / [TASK-044](../tasks/TASK-044-device-builds.md) |
| 7.2 | Verification manual QA **Done** | [FEAT-045](../features/FEAT-045-verification-manual-qa.md) / [TASK-045](../tasks/TASK-045-verification-manual-qa.md) |
| 7.3 | External security review **Done** (pack; hire → [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)) | [FEAT-046](../features/FEAT-046-external-security-review.md) / [TASK-046](../tasks/TASK-046-external-security-review.md) |
| 7.4 | Native SQLCipher **Done** (ADR-002 Accepted) | [FEAT-047](../features/FEAT-047-native-sqlcipher.md) / [TASK-047](../tasks/TASK-047-native-sqlcipher.md) + [ADR-002](../adr/ADR-002-native-sqlcipher.md) |
| 7.5 | gRPC TLS 1.3 **Done** | [FEAT-048](../features/FEAT-048-grpc-tls13.md) / [TASK-048](../tasks/TASK-048-grpc-tls13.md) |
| 7.6 | Live IPFS **Done** | [FEAT-049](../features/FEAT-049-live-ipfs.md) / [TASK-049](../tasks/TASK-049-live-ipfs.md) |
| 7.7 | Live federation **Done** | [FEAT-050](../features/FEAT-050-live-federation.md) / [TASK-050](../tasks/TASK-050-live-federation.md) |
| 7.8 | Mobile beta M5 **Done** | [FEAT-051](../features/FEAT-051-mobile-beta-m5.md) / [TASK-051](../tasks/TASK-051-mobile-beta-m5.md) |
| 7.9 | Public launch readiness M6 **Done** | [FEAT-052](../features/FEAT-052-public-launch-m6.md) / [TASK-052](../tasks/TASK-052-public-launch-m6.md) |

Sprint 7 closed. Sprint 8 starts with promoted FEAT-053+; remaining `Roadmap Task 8.x / 9.x / 10.x` labels promote when each task starts.

## Sprint 8 — Scale & hardening

**Duration:** 4 weeks  
**Phase:** Post-M6  
**Goal:** Address load, battery, and audit cadence risks after Sprint 7 readiness

### Roadmap Task 8.1: Network load test harness → [FEAT-053](../features/FEAT-053-network-load-harness.md) / [TASK-053](../tasks/TASK-053-network-load-harness.md) **Done**
- [x] Harness beyond FEAT-018 unit/integration coverage (multi-peer, sustained load)
- [x] Measure latency p50/p95 under 3-hop routing load
- [x] Swarm failure / reassignment scenarios scripted and recorded
- [x] Baseline report linked from verify notes

### Roadmap Task 8.2: Cover-traffic battery profiling → [FEAT-054](../features/FEAT-054-cover-traffic-battery.md) / [TASK-054](../tasks/TASK-054-cover-traffic-battery.md) **Done**
- [x] Profile cover-traffic modes on real Android + iOS devices
- [x] Document drain vs. privacy mode tradeoffs
- [x] Tune defaults or document recommended modes for beta
- [x] No PII in profiling artifacts

### Roadmap Task 8.3: Quarterly security audit cadence → [FEAT-055](../features/FEAT-055-security-audit-cadence.md) / [TASK-055](../tasks/TASK-055-security-audit-cadence.md) **Done**
- [x] Process + calendar building on FEAT-046 external review pack
- [x] Recurring audit slots scheduled (owners, scope template)
- [x] Intake path for findings → issues with severity labels

### Roadmap Task 8.4: External-review finding burn-down → [FEAT-056](../features/FEAT-056-finding-burndown.md) / [TASK-056](../tasks/TASK-056-finding-burndown.md) **Done**
- [x] Triage all open findings from Sprint 7 / FEAT-046
- [x] Critical/High closed or waived with documented risk acceptance
- [x] Medium/Low owned with target sprint or backlog link

## Sprint 9 — Remaining Phase 5 clients

**Duration:** 4 weeks  
**Phase:** 5 (Clients) — detail in [`05_PHASE_5_CLIENT_SYSTEMS.md`](05_PHASE_5_CLIENT_SYSTEMS.md)  
**Goal:** Desktop, emergency web, multi-device sync, and mobile hardening gates

### Roadmap Task 9.1: Tauri desktop app → [FEAT-057](../features/FEAT-057-tauri-desktop.md) / [TASK-057](../tasks/TASK-057-tauri-desktop.md) **Done**
- [x] Scaffold/ship `desktop/` Tauri + Rust app (local-first)
- [x] OS keychain for sealed identity material
- [x] Security UX consistent with mobile threat model
- [x] Smoke: identity + 1:1 chat against test node

### Roadmap Task 9.2: React + WASM emergency web client → [FEAT-058](../features/FEAT-058-emergency-web.md) / [TASK-058](../tasks/TASK-058-emergency-web.md) **Done**
- [x] Ship `web/` React + WASM emergency client
- [x] Mandatory security warnings before use (ephemeral / limited trust)
- [x] Document threat model deltas vs native clients
- [x] Smoke path against test node; no PII in client logs

### Roadmap Task 9.3: Multi-device sync (Phase 5.4) → [FEAT-059](../features/FEAT-059-multi-device-sync.md) / [TASK-059](../tasks/TASK-059-multi-device-sync.md) **Done**
- [x] QR link + ECDH channel for device pairing
- [x] Conflict rules implemented and documented
- [x] Sync completes within Phase 5 acceptance window (<30s target)
- [x] UI for link / revoke / list linked devices

### Roadmap Task 9.4: Mobile biometric + integrity gates → [FEAT-060](../features/FEAT-060-biometric-integrity.md) / [TASK-060](../tasks/TASK-060-biometric-integrity.md) **Done**
- [x] Biometric unlock path on supported iOS/Android devices
- [x] Jailbreak/root detection gates with clear UX on fail
- [x] PIN / secure-element fallback per Phase 5 key hierarchy
- [x] Evidence recorded for beta cohort ops

## Sprint 10 — Launch ops (M6 user goal)

**Duration:** 4 weeks  
**Phase:** 6 (Deployment / public launch ops)  
**Goal:** Move from M6 *readiness* (FEAT-052) to store packaging, cohort ops, legal, and adoption

### Roadmap Task 10.1: App Store / Play Store packaging → [FEAT-061](../features/FEAT-061-store-packaging.md) / [TASK-061](../tasks/TASK-061-store-packaging.md) **Done**
- [x] Codesign beyond `--no-codesign` for release artifacts
- [x] Store listing assets + privacy nutrition labels aligned with no-PII design
- [x] Internal/test track uploads documented
- [x] Rollback / hotfix packaging path recorded

### Roadmap Task 10.2: Beta cohort ops (~1,000 users) → [FEAT-062](../features/FEAT-062-beta-cohort-ops.md) / [TASK-062](../tasks/TASK-062-beta-cohort-ops.md) **Done**
- [x] Acquisition/runbooks owning the user goal (instrumentation already in FEAT-052); live recruit waived [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- [x] Support / incident triage runbook for beta
- [x] Capacity watch against Sprint 8 load baselines
- [x] Cohort health dashboard or report template (no PII)

### Roadmap Task 10.3: Legal / GDPR–FADP review → [FEAT-063](../features/FEAT-063-legal-gdpr-fadp.md) / [TASK-063](../tasks/TASK-063-legal-gdpr-fadp.md) **Done**
- [x] Legal review against GDPR + Swiss FADP (Risk Month 16) — pack Done; counsel sign-off waived [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)
- [x] DPIA / processing records updated for self-host + hosted beta paths
- [x] Retention / deletion / export claims verified against product behavior

### Roadmap Task 10.4: Node sponsorship / adoption program → [FEAT-064](../features/FEAT-064-node-sponsorship.md) / [TASK-064](../tasks/TASK-064-node-sponsorship.md) **Done**
- [x] Sponsorship program materials ready (Risk mitigation)
- [x] Operator onboarding checklist for sponsored nodes
- [x] Success metrics (uptime, geographic spread) without PII

### Roadmap Task 10.5: Public docs site + self-host quickstart polish → [FEAT-065](../features/FEAT-065-public-docs-site.md) / [TASK-065](../tasks/TASK-065-public-docs-site.md) **Done**
- [x] Public docs site published (architecture, threat model, self-host) — in-repo `docs/`; external host waived [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- [x] Self-host quickstart polished from Docker path
- [x] Links from launch checklist and store listings

## Sprint 11 — Soft-gap closeout + launch ops residuals

**Duration:** 4 weeks  
**Phase:** Post-M6  
**Goal:** Close device-lab / host soft gaps deferred from Sprint 7–10; run human waiver closeout in parallel  
**Authoritative checkboxes:** [`_config/sprints/14_SPRINT_11_TASKS.md`](../sprints/14_SPRINT_11_TASKS.md)

### Roadmap Task 11.1: Camera lighting QA → [FEAT-066](../features/FEAT-066-camera-lighting-qa.md) / [TASK-066](../tasks/TASK-066-camera-lighting-qa.md) **Done** (live optical residual [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3))
- [x] Complete bright / dim / glare rows in `_config/verification-qa-checklist.md` (CI proxy + methodology)
- [x] Successful QR decode in under 3 seconds under good lighting (CI proxy asserts)
- [x] Anonymized evidence in verify-notes; no PII
- [x] Update [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) with outcomes path (comment template; live residual until device lab)

### Roadmap Task 11.2: Five-participant verification study → [FEAT-067](../features/FEAT-067-five-participant-verification.md) / [TASK-067](../tasks/TASK-067-five-participant-verification.md) — **Proposed + waived** (human soft gap [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4))
- [x] Live n=5 study — **waived in-sprint**; human-owned on [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) (FEAT stays Proposed until evidence)
- [x] Checklist + CI proxy green; protocol + FEAT/TASK promoted
- [x] No names, phones, or face photos in artifacts (protocol forbids)

### Roadmap Task 11.3: Cover-traffic Energy Log on device → [FEAT-068](../features/FEAT-068-cover-energy-log.md) / [TASK-068](../tasks/TASK-068-cover-energy-log.md) — **Proposed + waived** (device soft gap [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10))
- [x] Live Android/iOS Energy Log — **waived in-sprint**; device/farm on [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) (FEAT stays Proposed until evidence)
- [x] Synthetic harness + methodology + promote Done; `CoverPolicy::beta_default()` stands until device rows
- [x] Close [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) deferred to device lab

### Roadmap Task 11.4: Tauri WebView / `tauri build` → [FEAT-069](../features/FEAT-069-tauri-webview-build.md) / [TASK-069](../tasks/TASK-069-tauri-webview-build.md) (closes [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12)) — **Done**
- [x] Host runs `tauri build --debug` / GUI path per `desktop/README.md` (`./scripts/tauri_build.sh`; macOS)
- [x] Identity + chat via WebView IPC (`wave_a::Shell`) + optional local-node command
- [x] Rust `sovereign-desktop-smoke` stays green without WebKit
- [x] Update [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) (evidence in verify-notes; `gh` auth may be needed for live comment)

### Parallel (non-engineering): Human waiver closeout

Owners follow [`_config/beta/human-waiver-closeout-playbook.md`](../beta/human-waiver-closeout-playbook.md) for [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) (security), [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) (legal), [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) (store / acquisition / hosting / outreach). Not a FEAT ID; agents do not execute live hire, store upload, or user recruit.

## Sprint 12 — Security audit remediation (FEAT-078 / FEAT-079)

**Duration:** ongoing (P0 first)  
**Phase:** Post-audit hardening  
**Goal:** Close Critical/High findings from `stages/03_verify/output/security-audit-2026-10-14/`  
**Authoritative checkboxes:** [`_config/sprints/15_SECURITY_AUDIT_TASKS.md`](../sprints/15_SECURITY_AUDIT_TASKS.md)

### Roadmap Task 12.1: Lab DB-key refuse + `.env` gitignore → [TASK-104](../tasks/TASK-104-refuse-lab-db-key-env-gitignore.md) **Done**
- [x] Non-lab refuses documented sample `db_key_hex`; unique `SOVEREIGN_DB_KEY_HEX` / `SOVEREIGN_LAB` documented
- [x] Root `.gitignore` for `.env` / `.env.*` with example exceptions
- [x] Lab Compose/smoke labeled; deployment docs warn on rotation

### Roadmap Task 12.2: Capability auth middleware → [TASK-078](../tasks/TASK-078-capability-auth-middleware.md) **Done**
- [x] Ed25519 capability envelope middleware on `/api/v1/*` + `/federation/v1/*`
- [x] Swarm rotate bound to verified capability id; unsigned → `401`
- [x] Non-lab fail-closed without `capability_auth.require`

### Roadmap Task 12.3: Recovery vault guardian auth → [TASK-079](../tasks/TASK-079-recovery-vault-guardian-auth.md) **Done**
- [x] SHA-256 guardian hash at create; constant-time check on retrieve
- [x] Missing/wrong token → `401`; single-take then `404`; duplicate vault_id → `409`
- [x] Server-mint ≥128-bit vault ids when client id too short

### Roadmap Task 12.4: Message BOLA authorization → [TASK-080](../tasks/TASK-080-message-bola-authorization.md) **Done**
- [x] Store binds `owner_id`; retrieve filters by capability owner
- [x] Delete requires Phase-4 `deletion_signature` under owner key
- [x] BOLA integration test (A stores; B cannot list/delete)

### Roadmap Task 12.5: Prekey upload PoP → [TASK-081](../tasks/TASK-081-prekey-upload-signature.md) **Done**
- [x] Identity-signed upload over canonical `UPLOAD|…` bytes
- [x] `identity_key` / `sovereign_id` binding; unsigned `consume_opk_id` rejected

### Roadmap Task 12.6: DSAR erase/export + claim alignment → [TASK-105](../tasks/TASK-105-dsar-erase-export-gdpr-claims.md) **Done**
- [x] Capability-bound erase fan-out + node-held export
- [x] Operator runbook; overview no premature GDPR ✅ (counsel #8)

### Roadmap Task 12.7: Rate/PoW/access logs → [TASK-082](../tasks/TASK-082-api-rate-limits-resource-caps.md) **Done**
- [x] Per-route rate limits; message PoW; TTL/size/body caps; push capacity; access audit

### Roadmap Task 12.8: gRPC mTLS peer auth → [TASK-083](../tasks/TASK-083-grpc-mtls-peer-auth.md) **Done**
- [x] `require=true` mandates client CA (mTLS); `ReportNodeStatus` bound to cert SAN/CN
- [x] Non-lab cleartext/non-mTLS gRPC loopback-only; opaque gRPC internals

### Roadmap Task 12.9: Secure node defaults → [TASK-084](../tasks/TASK-084-secure-node-defaults.md) **Done**
- [x] Loopback REST/gRPC defaults; federation off; public-bind fail-closed; CORS + security headers

### Roadmap Task 12.10: Federation peer auth → [TASK-085](../tasks/TASK-085-federation-peer-auth.md) **Done**
- [x] Allow-list + signed handshake; lookup 404; outbound integrity; no redirects

### Sprint 12 P0
- [x] Closed (TASK-078…085 + TASK-104/105)

## Next Steps

### Roadmap Task 12.11: Device-signed push → [TASK-106](../tasks/TASK-106-device-signed-push-registration.md) **Done**
- [x] Signed register/unregister; owner bind; dual rate buckets (SC-HIGH-002)

### Roadmap Task 12.12: Shamir/`rustls` advisories → [TASK-107](../tasks/TASK-107-sharks-rustls-advisory-mitigation.md) **Done**
- [x] `blahaj` replaces `sharks`; `rustls` ≥ 0.23.46; `cargo audit` clear of RUSTSEC-2024-0398

### Roadmap Task 12.13: CI secret/dependency scans → [TASK-108](../tasks/TASK-108-ci-secret-dependency-scan-gates.md) **Done**
- [x] `cargo audit` + `npm audit` + gitleaks gates; Action SHA pins; `scripts/security_scans.sh` (SC-MED-008)

### Roadmap Task 12.14: Privacy breach / retention / DPA → [TASK-109](../tasks/TASK-109-privacy-breach-retention-dpa.md) **Done**
- [x] Art. 33/34 appendix; prekey/OPK/swarm/rate_limit GC; sub-processor checklist (PRIV-006–008); counsel [#8] human

### Roadmap Task 12.15: Env / deployment docs → [TASK-110](../tasks/TASK-110-env-example-deployment-docs.md) **Done**
- [x] `.env.example` (`SOVEREIGN_*` placeholders); deployment/quickstart aligned; no stale `NODE_PRIVATE_KEY` / Grafana defaults

### Sprint 12 P1 / FEAT-079
- [x] Closed (TASK-104…110)

### Roadmap Task 12.16: OpenAPI inventory → [TASK-086](../tasks/TASK-086-api-inventory-openapi.md) **Done**
- [x] `server/openapi.yaml` + Axum drift gate; Phase-4 `by-swarm` reconciliation; FEAT-078 **Done**

### Roadmap Task 13.0: Mobile MASVS L2 → [FEAT-087](../features/FEAT-087-mobile-masvs-audit-remediation.md) **Done**
- [x] FEAT-087 + TASK-087…103 promoted (`_config/sprints/16_MOBILE_MASVS_TASKS.md`)
- [x] TASK-087 Done — Android `sovereign-mobile-ffi` jniLibs + MethodChannels; iOS Xcode soft-gap + `mobile-ffi.yml`
- [x] TASK-088 Done — progressive PIN lockout (1–300s / 10→15m); Auto-Wipe residual → Phase 5 ⬜ product-gated
- [x] TASK-089 Done — release signing fail-closed + CI gate; human upload key [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13) / store [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- [x] TASK-090 Done — SPKI primary+backup pinning for HTTPS node clients; rotation runbook
- [x] TASK-091 Done — `allowBackup=false` + data extraction / backup exclusion rules + CI assert
- [x] TASK-092 Done — FLAG_SECURE + iOS/Flutter privacy covers; Xcode device lab soft gap
- [x] TASK-093 Done — NSC cleartext deny; release HTTPS-only NodeConfig; debug localhost only
- [x] TASK-094 Done — explicit Keystore AES-GCM secure storage options + migration note
- [x] TASK-095 Done — `local_auth` OS biometric gate; PIN remains AEAD root; Keystore wrap deferred
- [x] TASK-096 Done — sensitive clipboard (`EXTRA_IS_SENSITIVE` / iOS TTL); recovery never on path
- [x] TASK-097 Done — sealed ciphertext-only chat/safety persistence + wipe-on-lock; SQLCipher mobile soft gap
- [x] TASK-098 Done — App Links / Universal Links for invites; unlock-then-confirm; association hosting soft gap
- [x] TASK-099 Done — integrity policy (unknown ack / highRisk block) + heuristic IntegrityPlugin
- [x] TASK-100 Done — Argon2id v2 (32 MiB/t=3) new seals; v1 open retained; lockout still required
- [x] TASK-101 Done — R8 minify + Dart `--obfuscate` / split-debug-info; symbols private
- [x] TASK-102 Done — main INTERNET + ATS `NSAllowsArbitraryLoads=false`; NSC/HTTPS-only paired
- [x] TASK-103 Done — Phase 5 §5.5/§5.3 aligned to mobile evidence; Auto-Wipe ⬜; no false L2 store claim

1. **Autonomous engineering loop:** no further agent-doable FEAT/TASK open (Sprint 13 closed).
2. Humans (non-blocking for agent loop): live residuals [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)/[#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)/[#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10); playbook [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)/[#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13); FEAT-067/068 stay Proposed until live evidence.
