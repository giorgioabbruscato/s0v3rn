# TASK-090: Certificate / public-key pinning for node TLS

**ID:** TASK-090  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] SPKI pin-set with at least one backup pin for production node identity path
- [ ] Documented pin rotation procedure
- [ ] Proxy with custom CA fails handshake in verification
- [ ] Backup pin rotation tested
- [ ] Pairing with mTLS deferred unless ADR requires it (document residual)
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** mobile HTTP(S) client / native TLS pinning for node base URL  
**Out:** server-side TLS issuance (FEAT-048); full api-audit of node auth

## Dependencies

- Related: TASK-093 (NSC cleartext); FEAT-048 TLS 1.3 server

## Files and Crates

- `mobile/lib/chat/chat_smoke_client.dart` (and future production client)
- Android NSC / iOS ATS pinning path as chosen
- `_config/security.md` / deployment TLS notes

## Implementation Notes

1. Prefer SPKI pins over raw cert pins.
2. Consider Rust/native TLS if Dart `http` cannot pin safely.

## Test Plan

- Device/emulator: mitmproxy custom CA → fail
- Unit/integration around pin mismatch errors

## Documentation Updates

- Pin rotation runbook snippet; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete
- [ ] Public APIs documented for security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
