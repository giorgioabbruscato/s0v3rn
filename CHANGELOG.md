# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/).
Unreleased bullets that describe real work must cite `FEAT-XXX` or `TASK-XXX`.

## [Unreleased]

### Added

- FEAT-087 + TASK-087…103 promoted: mobile MASVS L2 audit remediation specs (`_config/sprints/16_MOBILE_MASVS_TASKS.md`)
- FEAT-087 + TASK-103 Done: Phase 5 §5.5/§5.3 aligned to mobile evidence (Auto-Wipe ⬜ product-gated; no false store L2 claim); Sprint 13 closed
- FEAT-087 TASK-102 Done: main-manifest `INTERNET` + iOS ATS `NSAllowsArbitraryLoads=false`; paired with TASK-093 NSC/HTTPS-only; transport doc + CI assert
- FEAT-087 TASK-101 Done: Android R8 minify/shrink + Flutter `--obfuscate --split-debug-info`; mapping/symbols gitignored / CI private artifacts
- FEAT-087 TASK-100 Done: Argon2id PIN KDF v2 (32 MiB/t=3) for new seals; v1 open retained; TASK-088 lockout still required
- FEAT-087 TASK-099 Done: integrity policy (standard unknown→ack; highRisk→block) + heuristic `IntegrityPlugin`; residual documented
- FEAT-087 TASK-098 Done: HTTPS App Links / Universal Links for invites (`invite.sovereign.chat`); custom scheme secondary; unlock-then-confirm; association hosting soft gap
- FEAT-087 TASK-097 Done: sealed ciphertext-only conversation/safety persistence + wipe-on-lock/logout; native SQLCipher mobile soft gap (Keystore blobs)
- FEAT-087 TASK-096 Done: sensitive clipboard helper (`EXTRA_IS_SENSITIVE` / iOS pasteboard TTL + auto-clear); invite/devices only; recovery never on path
- FEAT-087 TASK-095 Done: wire `local_auth` OS biometric session gate (`FlutterFragmentActivity`); PIN remains AEAD root; biometric Keystore wrap deferred
- FEAT-087 TASK-094 Done: explicit Android Keystore RSA-OAEP + AES-GCM secure storage (`SovereignSecureStorage`); migration note for namespace cutover
- FEAT-087 TASK-093 Done: Android NSC cleartext deny (debug localhost allowlist); release NodeConfig HTTPS-only; remote http:// rejected even with ack
- FEAT-087 TASK-092 Done: Android `FLAG_SECURE`, iOS privacy covers, Flutter `ScreenPrivacyGuard`; CI hook assert; Xcode device lab soft gap
- FEAT-087 TASK-091 Done: Android `allowBackup=false` with full backup/data-extraction exclusions; CI manifest assert
- FEAT-087 TASK-090 Done: SPKI primary+backup TLS pinning for HTTPS home-node clients; pin rotation runbook; HTTPS settings require pins
- FEAT-087 TASK-089 Done: Android release signing fail-closed (upload keystore / lab opt-in); CI debug-cert reject; human upload key [#13] / store [#9]
- FEAT-087 TASK-088 Done: progressive PIN unlock lockout (1–300s backoff; 10 fails → 15m cooldown); persisted attempt counters; Auto-Wipe residual deferred to TASK-103
- FEAT-087 TASK-087 Done: `sovereign-mobile-ffi` cdylib + Android JNI MethodChannels (`sovereign.identity` / `sovereign.message`); jniLibs packaged; release fail-closed; iOS Xcode staticlib soft-gap + `mobile-ffi.yml` CI path
- FEAT-078 TASK-086 Done: REST OpenAPI inventory (`server/openapi.yaml`), Axum drift gate (`scripts/check_openapi_routes.py`), Phase-4 `by-swarm` path reconciliation; GraphQL/webhooks/`sovereign-api` crate explicitly absent (API9)
- FEAT-079 TASK-110 Done: `.env.example` with `SOVEREIGN_*` placeholders; deployment/quickstart/README aligned (no stale `NODE_PRIVATE_KEY` / Grafana defaults); lab Compose banners unchanged (Secrets P1 docs)
- FEAT-079 TASK-109 Done: Art. 33/34 breach appendix (72h), prekey/OPK/swarm/rate_limit retention GC, sub-processor/DPA checklist before live push/hosted beta (PRIV-006–008); counsel [#8] remains human
- FEAT-079 TASK-108 Done: CI/local security scan gates — `cargo audit`, `npm audit` (web/desktop high+), gitleaks; Action SHA pins; `scripts/security_scans.sh` + `_config/security-scans.md` (SC-MED-008)
- FEAT-079 TASK-107 Done: replace `sharks` 0.5.0 with `blahaj` 0.6 (RUSTSEC-2024-0398); bump `rustls` to 0.23.46 (SC-HIGH-006)
- FEAT-079 TASK-106 Done: device-signed push register/unregister (`PUSH-REG`/`PUSH-UNREG` Ed25519); owner-bound device slots; per-device + per-identity rate buckets (SC-HIGH-002)
- FEAT-078 TASK-085 Done: federation peer auth — `peer_keys` allow-list + Ed25519 signed handshake/lookup/relay; unknown lookup `404`; outbound JSON integrity; `redirect::Policy::none()` (SC-HIGH-001 federation)
- FEAT-078 TASK-084 Done: secure-by-default networking — loopback REST/gRPC defaults, federation off, non-lab public bind fail-closed (`http.tls_terminated` + `grpc_tls.require`), CORS allow-list, baseline security headers, explicit body limit (SC-HIGH-004)
- FEAT-078 TASK-083 Done: gRPC mTLS (`client_ca_path` / `SOVEREIGN_GRPC_TLS_CLIENT_CA`); `require=true` mandates mutual TLS; `ReportNodeStatus` bound to peer cert SAN/CN with reputation clamp; non-lab cleartext/non-mTLS loopback-only; opaque gRPC internals (SC-HIGH-001 / SC-HIGH-004 gRPC)
- FEAT-078 TASK-082 Done: abuse controls — per-route rate limits, message-store PoW verify, TTL/ciphertext/body caps, push capacity/TTL, structured access audit logs (SC-HIGH-005 / SC-MED-009)
- FEAT-079 TASK-105 Done: DSAR erase/export-by-proof (`/api/v1/dsar/*`), operator runbook, and GDPR/FADP claim alignment (no premature ✅; counsel #8) (SC-HIGH-007–009)
- FEAT-078 TASK-081 Done: prekey upload requires identity Ed25519 `signature` over canonical bundle hash + sovereign_id; unsigned/forged and OPK consume without PoP → 401 (SC-CRIT-002)
- FEAT-078 TASK-080 Done: message BOLA — store binds `owner_id`; retrieve filters by capability owner; delete requires Phase-4 `deletion_signature` (SC-CRIT-001)
- FEAT-078 TASK-079 Done: recovery vault stores SHA-256 guardian hash; retrieve requires `X-Sovereign-Guardian-Token` (constant-time); duplicate vault_id → 409; short ids server-minted (SC-CRIT-003)
- FEAT-078 TASK-078 Done: Ed25519 capability auth middleware on `/api/v1/*` + `/federation/v1/*` (headers + nonce replay); swarm rotate bound to capability id; non-lab fail-closed without `capability_auth.require` (API2 / SC-HIGH-001)
- FEAT-078/079 security-audit remediation specs promoted (`_config/sprints/15_SECURITY_AUDIT_TASKS.md`); TASK-104 Done: non-lab refuses sample SQLCipher keys (`SOVEREIGN_LAB` / `node.lab`), `.env` gitignore, lab-only Compose/smoke labels (SC-HIGH-003)
- FEAT-069 Tauri WebView / `tauri build`: `src-tauri` invoke → `wave_a::Shell`, isolated `desktop/ui`, `tauri_build.sh`; headless smoke retained (TASK-069)
- FEAT-067/068 promoted with study/Energy-Log protocols; Status remains Proposed pending human n=5 study [#4] and device Energy Log [#10] (TASK-067/068)
- Local security review notes for Wave A + Sprint 11 soft-gap landings (`stages/03_verify/output/security-review-wave-a-sprint11.md`); external audit remains human-owned (FEAT-069, FEAT-070)
- FEAT-070 Conversation UI: list, thread, and composer replace Flutter chat smoke; fixture seal/open bridge; typed offline/session/AEAD errors (TASK-070)
- FEAT-071 Contact invite UX: `Sov_` / `sovereign://u/` / `sovid1:` QR share + add-contact; deep-link capture helper (TASK-071)
- FEAT-072 Privacy-preserving push: ADR-003 wake-only payload allowlist, opaque token register, settings + mute honor (TASK-072)
- FEAT-073 Delivery/offline UX: outbox queue, flush on reconnect, delivery ticks (no read receipts) (TASK-073)
- FEAT-074 In-chat media: tier limits, fixture encrypt bridge, media bubble / expired state (TASK-074)
- FEAT-075 Mute / block / report: local ID store + safety sheet; reports without plaintext (TASK-075)
- FEAT-077 Self-host node config: URL parse, insecure-HTTP ack, health gate, settings screen (TASK-077)
- FEAT-066 Camera lighting QA: CI proxy matrix (&lt;3s budget), ColorFilter smoke, device-lab runbook; live optical soft gap [#3] (TASK-066)
- FEAT-065 Public docs site (`docs/`) + polished Docker self-host quickstart; external hosting waived [#9] (TASK-065)
- FEAT-064 Node sponsorship/adoption pack: program overview, onboarding checklist, no-PII metrics (TASK-064)
- FEAT-063 GDPR/FADP legal pack: DPIA/processing records + retention/export claims; counsel waived [#8] (TASK-063)
- FEAT-062 Beta cohort ops: acquisition/support/capacity packs + no-PII health template; live recruit waived [#9] (TASK-062)
- FEAT-061 App Store / Play packaging readiness pack (runbooks, nutrition labels, rollback); human upload [#9] (TASK-061)
- FEAT-060 Mobile biometric + integrity gates with PIN/secure-element fallback; CI fixture smoke; device-lab soft gap (TASK-060)
- FEAT-059 Multi-device sync: QR+ECDH pairing, conflict rules, &lt;30s merge smoke, link/revoke/list UI (TASK-059)
- FEAT-058 Emergency web React + WASM client with mandatory security gate, threat deltas, local-node smoke (TASK-058)
- FEAT-057 Tauri desktop Done: keychain path, security UX, `desktop_smoke.sh`; WebView soft gap #12 (TASK-057)
- FEAT-056 External-review finding burn-down: triage #3–#11 with risk acceptance and sprint ownership (TASK-056)
- FEAT-055 Quarterly security audit cadence process, calendar template, and findings intake path (TASK-055)
- FEAT-054 Cover-traffic battery profiling harness, drain/privacy tradeoffs, beta `CoverPolicy::beta_default` (TASK-054)
- FEAT-053 Network load harness: multi-peer 3-hop p50/p95, swarm failure/reassignment, baseline report (TASK-053)
- FEAT-052 M6 public launch readiness pack: evidence index, GDPR/FADP ops, capacity plan; human-owned #7/#8/#9; promoted FEAT-053 for Sprint 8 Task 8.1 (TASK-052)
- FEAT-051 Mobile beta M5: Keychain/Keystore sealed-identity store, HomeShell (Identity/Verify/Chat), local-node chat smoke (TASK-051)
- FEAT-050 Live multi-node federation (outbound peer client, compose topology, dual-node smoke; TLS-aware `https://` peers) (TASK-050)
- FEAT-049 Live Kubo/HTTP IPFS peer for Large-tier put/get/delete; compose + skippable integration test (TASK-049)
- FEAT-048 gRPC TLS 1.3 via tonic/rustls, compose overlay, and TLS smoke test (TASK-048)
- FEAT-047 Native SQLCipher DB encryption at rest with soft-gap migration; ADR-002 Accepted (TASK-047)
- FEAT-046 External security review scope pack, engagement runbook, sign-off placeholder; hire/findings tracked (#5/#6) (TASK-046)
- FEAT-045 Verification manual QA: `mobile_scanner` live path, simulate→plugin docs, checklist waivers (#3/#4) (TASK-045)
- FEAT-044 Device platform builds: CI + host script for APK and iOS `--no-codesign` (TASK-044)
- FEAT-043 Federation protocol endpoints and Dockerfile (TASK-043)
- FEAT-042 gRPC NodeService with four RPCs (TASK-042)
- FEAT-041 Recovery vault API with hard 24h TTL (TASK-041)
- FEAT-040 Swarm assignment and rotation API (TASK-040)
- FEAT-039 Pre-key management API with rate limiting (TASK-039)
- FEAT-038 Message store/retrieve/delete REST endpoints (TASK-038)
- FEAT-037 SQLite DB layer with migrations and sealed columns (TASK-037)
- FEAT-036 Server binary with TOML/env config and /health (TASK-036)
- FEAT-035 File sharing e2e across tiers with erasure survival (TASK-035)
- FEAT-034 Group chat e2e (5 members, 100 messages, add/remove) (TASK-034)
- FEAT-033 File size tiers and in-memory IPFS stub with 24h TTL (TASK-033)
- FEAT-032 File Reed-Solomon RS(7,4) and RS(10,7) (TASK-032)
- FEAT-031 AES-GCM file encryption with chunking and progress (TASK-031)
- FEAT-030 Group message encryption and 200-member limit (TASK-030)
- FEAT-029 Group member add/remove and admin MGK rotation (TASK-029)
- FEAT-028 Hierarchical group MGK/epoch/message keys (TASK-028)
- FEAT-027 Session security fuzz and audit notes (TASK-027)
- FEAT-026 X3DH→Ratchet e2e (1000 messages, FS/PCS checks) (TASK-026)
- FEAT-025 Session soft resync and hard gap failure (TASK-025)
- FEAT-024 Ratchet AES-GCM seal/open with out-of-order buffering (TASK-024)
- FEAT-023 Double Ratchet state management and encrypted session store (TASK-023)
- FEAT-022 Pre-key SPK verification and MITM rejection (TASK-022)
- FEAT-021 X3DH handshake with OPK fallback and matched shared secrets (TASK-021)
- FEAT-020 Pre-key bundle generation, replenishment, and swarm directory (TASK-020)
- FEAT-019 Cover traffic modes with battery and Wi-Fi gates (TASK-019)
- FEAT-018 Ten-node testnet harness with failure and load checks (TASK-018)
- FEAT-017 Swarm message store/retrieve with TTL, poll, and ACKs (TASK-017)
- FEAT-016 Hash-based 7-node swarm with Reed-Solomon (7,4) shares (TASK-016)
- FEAT-015 Relay node selection with geo diversity and reputation filtering (TASK-015)
- FEAT-014 Fixed-size 3-hop onion packets in `sovereign-network` (TASK-014)
- FEAT-013 E2E verification golden vectors linking Rust SafetyNumber to Flutter UI (TASK-013)
- FEAT-012 PoW-protected stranger message send path in `sovereign-protocol` (TASK-012)
- FEAT-011 Flutter verification UI (emoji, QR, status, video mockup) (TASK-011)
- FEAT-010 Stranger rate limiting, spam-report difficulty boost, behavioral fingerprint (TASK-010)
- FEAT-009 SHA-256 proof-of-work engine with Phase 1 difficulty calibration (TASK-009)
- FEAT-008 Pairwise safety numbers (HMAC-SHA512 → 6 emoji + 4-digit checksum) (TASK-008)
- FEAT-007 Sprint 1.6 crypto security considerations and Flutter FFI identity contract docs (TASK-007)
- FEAT-006 Sprint 1.5 recovery/persist integration tests, key-gen performance assert, secret non-leakage checks (TASK-006)
- FEAT-005 Shamir N=5/K=3 recovery shares, guardian AEAD seal, and 24h recovery vault (TASK-005)
- FEAT-004 BIP-39 12/24-word mnemonic export/restore via HKDF master entropy (TASK-004)
- FEAT-003 Secure identity seal (AES-256-GCM + Argon2id PIN) and `sovereign-storage` keystore (memory + OS keyring) (TASK-003, ADR-001)
- FEAT-002 Cryptographic identity generation in `sovereign-crypto` (`Identity::generate`, `Sov_` public IDs) (TASK-002)
- FEAT-001 Cursor-centric ICM workspace layout (`AGENTS.md`, `CONTEXT.md`, `stages/`, `_config/`) for agent navigation (TASK-001)

### Changed

- CI: GitHub Actions limited to `workflow_dispatch` (no push/PR) until the repo is public; restore triggers in `.github/workflows/` at public launch (FEAT-044)
- FEAT-076 Desktop Wave A parity Done: `wave_a::Shell` (list/thread/settings/invite/outbox/mute) + thin UI panels + smoke; WebView closed via FEAT-069; Double Ratchet on desktop send (TASK-076)
- FEAT-057 soft gap #12 closed for recorded macOS `tauri build --debug` (FEAT-069); optional CI WebKit matrix residual
- ADR-003 Accepted: sealed / metadata-minimized push constrains FEAT-072


- TASK-001 Relocated historical specs and living doc roots from `docs/` to `_config/`

### Deprecated

### Removed

### Fixed

### Security
