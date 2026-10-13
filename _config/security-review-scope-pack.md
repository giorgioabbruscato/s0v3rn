# External security review — scope pack (FEAT-046)

**Audience:** external reviewer + maintainers  
**Classification:** public repo content — **no production secrets, private keys, or PII**  
**Date:** 2026-10-14  
**Related:** FEAT/TASK-046, Sprint 7 Task 7.3

## 1. Threat model pointers

Primary Layer 3 security constraints:

| Doc | Use |
|-----|-----|
| [`_config/security.md`](security.md) | Global rules: CSPRNG, constant-time compare, TLS 1.3, no UI crypto, fail-secure errors |
| [`_config/crypto-security.md`](crypto-security.md) | Identity/crypto assets, logging bans, FFI purity |
| [`_config/architecture.md`](architecture.md) | Crate graph and client/server layout |
| [`_config/architecture-decisions.md`](architecture-decisions.md) | Historical Accepted decisions (do not rewrite) |
| [`_config/adr/ADR-001-*.md`](adr/) / [`ADR-002-native-sqlcipher.md`](adr/ADR-002-native-sqlcipher.md) | Keystore + SQLCipher decisions |
| [`_config/ffi-flutter-identity.md`](ffi-flutter-identity.md) | Flutter ↔ Rust identity FFI contract |

**In-scope threat themes (suggested focus):**

1. Cryptographic identity, X3DH / Double Ratchet, safety numbers, recovery (Shamir / vault TTL)
2. Server as dumb relay: sealed payloads, no plaintext logging, rate-limit / PoW abuse paths
3. Network: onion packets, swarm RS shares, cover traffic, federation handshake
4. Storage at rest: AEAD-column soft gap vs native SQLCipher (ADR-002 Proposed)
5. Transport: gRPC `:8444` TLS 1.3 soft gap; REST exposure
6. Mobile FFI boundary: no Dart crypto; camera QR handles **public** verifying keys only

**Out of scope for this pack’s default engagement** (unless contracted separately): App Store/Play signing infra, physical device lab, full GDPR legal opinion, pentest of third-party hosting.

## 2. Crates / modules inventory

Workspace members (`Cargo.toml`):

| Path | Role |
|------|------|
| `crates/sovereign-crypto` | Identity, X3DH, ratchet, PoW, safety numbers, file cipher, groups |
| `crates/sovereign-network` | Onion packets, node selection, swarm, cover traffic |
| `crates/sovereign-protocol` | Message send / antispam envelope |
| `crates/sovereign-storage` | Identity keystore (memory + OS keyring) |
| `server/` | Axum REST + Tonic gRPC node (`sovereign-node`); SQLite layer |

Clients (review boundary, not Rust crates):

| Path | Role |
|------|------|
| `mobile/` | Flutter UI; verification QR; **must not** implement crypto in Dart |
| `desktop/`, `web/` | Not required for M5; emergency web noted in architecture |

**Note:** Historical docs sometimes say `sovereign-api`; production API surface lives in `server/`.

## 3. Known soft gaps / residual risks

| ID | Topic | Status | Tracker |
|----|-------|--------|---------|
| FEAT-044 | Device APK/iOS builds | Done (iOS host soft-gapped → CI) | verify-notes-feat-044 |
| FEAT-045 | Camera lighting + 5-participant QA | Done with waivers | [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3), [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) |
| FEAT-046 | External review engagement | Pack Done; hire human-owned | [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) |
| FEAT-047 / ADR-002 | Native SQLCipher | Done | verify-notes-feat-047 |
| FEAT-048 | gRPC TLS 1.3 | Done | verify-notes-feat-048 |
| FEAT-049 | Live IPFS | Done | verify-notes-feat-049 |
| FEAT-050 | Live federation | Done | verify-notes-feat-050 |
| FEAT-051 / M5 | Mobile beta | Done | verify-notes-feat-051 |
| FEAT-052 / M6 | Public launch readiness | Done (eng.); auditor human-owned | [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7), m6-launch-readiness-pack |

Additional residual themes for reviewers:

- Formal external sign-off still human-owned ([#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7); this pack’s purpose)
- Mobile Rust AEAD cdylib soft gap (FEAT-051 FixtureIdentityFfi)
- Store distribution Out of M6 ([#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9))

## 4. Suggested review depth

**Minimum (M6-useful):** design review of crypto + server trust boundaries + soft-gap inventory validation.  
**Preferred:** time-boxed code review of `sovereign-crypto` + `server/` authz/logging + FFI contract.  
**Optional add-on:** network crate abuse cases; Flutter plugin permission surface.

Do **not** require unbounded “audit everything” inside one sprint.

## 5. Completeness checklist (self-audit)

- [x] Threat model / security doc pointers
- [x] Crate / module inventory
- [x] Soft-gap / residual list with FEAT IDs
- [x] Engagement process link ([`security-review-engagement.md`](security-review-engagement.md))
- [x] Sign-off / findings artifact path defined
- [x] No secrets or PII embedded in this pack

## 6. Contact / handoff

Maintainers: SovereignChat maintainers (repo owners).  
Engagement steps: [`_config/security-review-engagement.md`](security-review-engagement.md).  
Human hire tracker: [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5).  
Findings parent tracker: [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6).
