# TASK-090: Certificate / public-key pinning for node TLS

**ID:** TASK-090  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** High  
**Audit findings:** M-05  
**MASVS:** MASVS-NETWORK-1, MASVS-NETWORK-2  
**Owner area:** mobile / network  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Pin node TLS (SPKI pin-set with backup pin) so a trusted or user-installed CA cannot MITM home-node traffic for an L2 messenger client.

## Problem summary

`ChatSmokeClient` uses stock `http.Client()` with no pin-set, custom `SecurityContext`, or native pinning; no Android NSC pin-set or iOS pinning delegate.

## Acceptance Criteria

- [x] SPKI pin-set with at least one backup pin for production node identity path
- [x] Documented pin rotation procedure (`_config/tls-pin-rotation.md`)
- [x] Proxy with custom CA fails handshake in verification — unit: wrong SPKI rejected; `SecurityContext(withTrustedRoots: false)` forces pin check (device mitmproxy residual)
- [x] Backup pin rotation tested
- [x] Pairing with mTLS deferred unless ADR requires it (document residual)
- [x] CHANGELOG / FEAT-087 when Done

## Residual

- Device-lab mitmproxy with user CA (unit covers pin mismatch logic)
- mTLS client certs deferred (FEAT-048 server TLS + FEAT-078 capability auth)
- Static Android NSC `pin-set` unsuitable for arbitrary self-host URLs — Dart client pinning chosen

## Scope

**In:** mobile HTTP(S) client TLS pinning for node base URL  
**Out:** server-side TLS issuance (FEAT-048); full api-audit of node auth

## Dependencies

- Related: TASK-093 (NSC cleartext); FEAT-048 TLS 1.3 server

## Files and Crates

- `mobile/lib/network/spki_pinning.dart`, `pinned_http_client.dart`
- `mobile/lib/chat/chat_smoke_client.dart`, `mobile/lib/settings/node_config.dart`
- `_config/tls-pin-rotation.md`

## Implementation Notes

1. SPKI pins (Base64 SHA-256 of SubjectPublicKeyInfo), primary + distinct backup.
2. `createPinnedHttpClient` disables system trust roots so pins always apply (blocks user-CA MITM).
3. Digests via `package:crypto` (hash only); AEAD/keys remain Rust.

## Test Plan

- [x] Unit: openssl-matched SPKI digests; mismatch reject; backup rotation
- [x] UI: HTTPS requires pins to save
- [ ] Device: mitmproxy custom CA → fail (lab residual)

## Documentation Updates

- Pin rotation runbook; FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Feature/task docs complete
- [x] Public APIs documented for security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
