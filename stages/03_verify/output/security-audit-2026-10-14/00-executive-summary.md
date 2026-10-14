# SovereignChat — Security Audit Executive Summary

| Field | Value |
|-------|--------|
| **Project** | SovereignChat (`s0v3rn`) |
| **Stack** | Rust (Axum REST, Tonic gRPC, SQLite+SQLCipher); Flutter mobile; Tauri desktop; React+WASM emergency web |
| **Date** | 2026-10-14 |
| **Package** | Four-domain verify pass: OWASP Top 10, privacy engineering, secrets posture, PEAK threat hunt |
| **Method** | Source / design review per ICM stage `03_verify`; no live production SIEM; no legal sign-off |

---

## Scope caveats (read first)

1. **Threat hunting** was **in-repo / design-level only** (code, specs, logging surfaces). No live SIEM, EDR, or production log queries were run. Hunt outcomes are control and detection gaps, not confirmed live compromise.
2. **Privacy findings** are a **technical controls** assessment against GDPR/FADP engineering practices. **Final compliance determinations require legal / privacy counsel** (tracked as [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)). Accepted-risk privacy items are not legal clearance for a hosted offering.

---

## Combined severity counts (deduplicated)

Overlapping issues across OWASP, privacy, secrets, and hunt are counted **once**, with cross-references noted in the tables below.

| Severity | Count | Notes |
|----------|------:|-------|
| **Critical** | **3** | Message IDOR, prekey takeover, recovery guardian theater |
| **High** | **9** | 6 OWASP High + 3 privacy High (DSAR / claims); secrets DB-key merges into OWASP A02 |
| **Medium** | **15** | OWASP Medium (PIN once) + unique privacy retention/DPA/breach/classification + `.env` gitignore gap |
| **Low** | **6** | OWASP Low + privacy backup/basis docs + stale `.env.example` docs |
| **Info** | **5** | Clean/negative notes (injection, npm, secrets history, hunt H5, no analytics SDKs) |
| **Total findings** | **33** | Excludes Info |
| **Total with Info** | **38** | |

**Cross-report merge examples**

| Unified theme | Primary ID | Also reported as |
|---------------|------------|------------------|
| Unauthenticated message APIs | SC-CRIT-001 | OWASP A01; PRIV-009; Hunt H1 (store flood / authz) |
| Prekey overwrite without PoP | SC-CRIT-002 | OWASP A01; Hunt H4 |
| Recovery vault token theater | SC-CRIT-003 | OWASP A01 + A07; Hunt H2 |
| Hardcoded lab SQLCipher key | SC-HIGH-003 | OWASP A02; Secrets posture (lab Accepted Risk → Critical if prod) |
| Cleartext REST / optional gRPC TLS | SC-HIGH-004 | OWASP A02; Hunt H6 |
| No server PoW / flood controls | SC-HIGH-005 | OWASP A04; Hunt H1 / H7 / G-02 |
| Missing security access logs | SC-MED-009 | OWASP A09; Hunt G-01 |
| Thin CI / no secret or dep scan | SC-MED-008 | OWASP A08; Secrets P1 scanning |

---

## Top Critical / High findings

| ID | Severity | Domain | Title | File (primary) | Disposition |
|----|----------|--------|-------|----------------|-------------|
| SC-CRIT-001 | Critical | OWASP / Privacy / Hunt | Unauthenticated message retrieve/delete (IDOR) | `server/src/api/messages.rs` | Deferred |
| SC-CRIT-002 | Critical | OWASP / Hunt | Prekey upload without identity proof (X3DH MitM) | `server/src/api/prekeys.rs` | Deferred |
| SC-CRIT-003 | Critical | OWASP / Hunt | Recovery vault retrieve has no guardian authorization | `server/src/api/recovery.rs` | Deferred |
| SC-HIGH-001 | High | OWASP / Hunt | Unauthenticated swarm rotate / federation / gRPC mutations | `server/src/api/swarm.rs`, `federation.rs`, `grpc.rs` | Deferred |
| SC-HIGH-002 | High | OWASP / Hunt | Unauthenticated push token registration | `server/src/api/push.rs` | Deferred |
| SC-HIGH-003 | High | OWASP / Secrets | Hardcoded default SQLCipher key in shipped config | `server/config/default.toml` | Deferred (lab Accepted Risk until public bind) |
| SC-HIGH-004 | High | OWASP / Hunt | Cleartext REST + optional gRPC TLS on public binds | `server/config/default.toml`, `main.rs`, `grpc.rs` | Deferred |
| SC-HIGH-005 | High | OWASP / Hunt | Antispam / PoW not enforced on server message API | `server/src/api/messages.rs` | Deferred |
| SC-HIGH-006 | High | OWASP | `sharks` 0.5.0 Shamir bias (RUSTSEC-2024-0398) | `Cargo.toml` / `sovereign-crypto` | Deferred |
| SC-HIGH-007 | High | Privacy | DSAR access / portability APIs missing vs Phase 4 | `server/src/api/` (absent) | Deferred — hosted-beta blocker for Art. 15/20 claims |
| SC-HIGH-008 | High | Privacy | Erasure fan-out incomplete (prekeys, swarm, OPKs, push) | `server/src/db.rs`, `push.rs` | Deferred — hosted-beta blocker |
| SC-HIGH-009 | High | Privacy | Premature GDPR/FADP ✅ claims while counsel #8 open | `_config/project-overview.md` | Deferred — docs + counsel |

---

## Items checked clean (all four reports)

| Area | Result | Source |
|------|--------|--------|
| SQL / command / primary XSS injection (prioritized layers) | Clean | OWASP A03 |
| Provider API key prefixes in tree + ~80-commit history | Clean (0 live leaks) | Secrets |
| Tracked `.env*` / PEM private keys / JWT blobs / keystores | None found | Secrets |
| Docker build-args / image secret injection | Pass | Secrets |
| CI `secrets.*` / store signing secrets | Pass (workflow_dispatch only) | Secrets |
| Crypto hygiene (partial): Argon2id, AES-GCM, `OsRng`, `zeroize`, SQLCipher open | Sound patterns observed | OWASP A02 partial |
| `npm audit --omit=dev` (`web/`, `desktop/`) | 0 vulnerabilities | OWASP A06 |
| Analytics / crash / ads SDKs in app manifests | Absent | Privacy |
| Wake-only push design (ADR-003) + non-leakage tests | Positive control | Privacy / Hunt H5 companion |
| Secret material in reviewed server / crypto logging paths | Negative (no secret logging found) | Hunt H5 |
| Federation outbound logs (URL + byte lengths only) | Privacy-correct | Hunt / Privacy |

---

## Prioritized remediation plan

### P0 — This week (block public / internet-facing claims)

| # | Action | Domains | Unified IDs |
|---|--------|---------|-------------|
| 1 | Authenticate and authorize message store/retrieve/delete, prekey upload/replace, and recovery create/take; implement real guardian token verify (or remove server-held fragments) | OWASP, Hunt, Privacy (PRIV-009) | SC-CRIT-001–003 |
| 2 | Refuse start on documented sample `db_key_hex`; require unique `SOVEREIGN_DB_KEY_HEX` for non-lab; rotate if lab key ever bound on a reachable host; add `.env` / `.env.*` / `!.env.example` to root `.gitignore` | OWASP, Secrets | SC-HIGH-003; Secrets P0 |
| 3 | Stop premature GDPR/JSON-export ✅ claims; define DSAR operator runbook; implement erase/export-by-proof covering messages, prekeys, swarm, OPKs, push unregister (gate hosted beta marketing) | Privacy | SC-HIGH-007–009 |
| 4 | Enforce server PoW + IP/token-bucket rate limits + ciphertext size/TTL caps on REST message store and gRPC `RouteMessage`; add structured access audit logs (no bodies/tokens) | OWASP, Hunt G-01/G-02 | SC-HIGH-005, SC-MED-009 |
| 5 | Production TLS defaults: HTTPS for REST (or proxy+HSTS); `grpc_tls.require=true` off-loopback; federation/gRPC peer allowlist + mTLS; disable federation by default until auth is real | OWASP, Hunt H3/H6 | SC-HIGH-001, SC-HIGH-004 |

### P1 — Next hardening sprint

| # | Action | Domains |
|---|--------|---------|
| 6 | Device-signed push registration + rate limits; prekey PoP (identity signature) + IP+ID rate buckets | OWASP, Hunt H4/H8 |
| 7 | Replace or mitigate `sharks` (RUSTSEC-2024-0398); bump `rustls` ≥ 0.23.46 | OWASP A06 |
| 8 | CI gates: `cargo audit` + `npm audit` + gitleaks (or equivalent) on PR; pin Actions to full SHAs | OWASP A08, Secrets |
| 9 | Privacy: Art. 33/34 breach appendix (72h clock); retention jobs for prekeys/swarm/rate_limits; sub-processor/DPA checklist before live FCM/APNs or project-hosted nodes | Privacy PRIV-006–008 |
| 10 | Align deployment docs: real `.env.example` (`SOVEREIGN_*` placeholders) or remove stale `cp .env.example` guidance; keep lab keys out of copy-paste prod Compose | Secrets |

### P2 — Scheduled

| # | Action | Domains |
|---|--------|---------|
| 11 | HTTP security headers; Tauri CSP without `'unsafe-inline'`; PIN ≥ 8 (or 6+complexity+lockout); desktop/web node-URL SSRF allowlist | OWASP A02/A05/A10 |
| 12 | Opaque gRPC errors; federation `redirect::Policy::none()`; operator secrets SOP + rotation drill; publish hunt rules R5/R6 once journald collected | OWASP Low, Secrets P2, Hunt |
| 13 | Privacy: backup re-delete-on-restore runbook; counsel-harmonized lawful basis; keep DPIA pack current; consent schema only if telemetry/marketing appears | Privacy PRIV-005/010–012 |
| 14 | Implement planned `sc_*` Prometheus metrics; graduate Sigma rules R1–R8 into operator content when instrumentation lands | Hunt G-06 / G-11 |

---

## Domain rollups (raw → after merge)

| Domain | Raw findings / outcomes | After dedupe into unified set |
|--------|-------------------------|-------------------------------|
| **OWASP** | C3 / H6 / M10 / L3 / I4 (22 excl. Info) | Primary backbone of SC-* IDs; A07 guardian merged into SC-CRIT-003; PIN counted once |
| **Privacy** | H3 / M6 / L2 (+ 2 Accepted Risk) | +3 High, +4 Medium, +2 Low unique; PRIV-009 → SC-CRIT-001 |
| **Secrets** | 0 live leaks; posture gaps | DB key → SC-HIGH-003; `.env` gitignore → Medium; scanning → SC-MED-008 |
| **Threat hunt** | 5 confirmed gaps, 2 partial, 1 covered | No new Critical/High beyond OWASP; strengthens SC-CRIT/HIGH and logging Medium |

---

## Links to detailed reports

1. [OWASP Top 10 audit](./01-owasp-audit.md)
2. [Privacy engineering audit](./02-privacy-engineering.md)
3. [Secrets audit](./03-secrets-audit.md)
4. [Threat hunting package](./04-threat-hunting.md)

Interactive canvas (IDE): open `security-audit-2026-10-14.canvas.tsx` beside chat under the workspace `canvases/` directory.

---

## Executive verdict

SovereignChat’s **privacy-by-design core is real** (E2EE dumb-node, no analytics SDKs, wake-only push, clean secret history, injection-resistant DB layer), but the **node control plane is not production-hardened**: three Critical unauthenticated API paths (messages, prekeys, recovery), missing server-side abuse controls, lab SQLCipher keys in shipped config, and incomplete DSAR/erasure relative to public GDPR claims. Treat internet-facing or hosted-beta launch as **blocked** until P0 authz, secrets, TLS/federation, flood controls, and privacy-claim alignment land; counsel must still close [#8] before any compliance marketing.

---

*Consolidated 2026-10-14. Not a legal opinion. Not a live-environment clean bill of health.*
