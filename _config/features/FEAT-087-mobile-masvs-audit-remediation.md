# FEAT-087: Mobile MASVS L2 audit remediation

**ID:** FEAT-087  
**Status:** Done  
**Owners:** mobile / crypto / android / ios / build  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

The 2026-10-14 mobile security audit (`stages/03_verify/output/mobile-security-audit.md`) found Critical and High gaps that block any production or store beta claim of on-device E2EE (fixture FFI, debug-signed release, missing backup/PIN/network hardening). This feature tracks closing those findings to MASVS L2 readiness without inventing new product scope.

## Behavior

Engineering closes audit findings M-01–M-18 and actionable Low items via linked TASK-087…TASK-103. Positive Info findings (M-19, M-20) stay monitored; no new WebViews or hardcoded secrets. After promotion and implementation, release builds fail closed without native crypto, refuse cleartext off-localhost, and meet platform storage/network baselines.

Edge cases: debug/test flavors may keep fixtures and localhost cleartext; release/profile must not.

## Architecture

- Flutter `mobile/` UI and platform configs (Android/iOS)
- Rust `sovereign-crypto` linked via crate `sovereign-mobile-ffi` (cdylib/staticlib + MethodChannel; no Dart crypto)
- Existing specs: `_config/ffi-flutter-identity.md`, `_config/crypto-security.md`, FEAT-047 (SQLCipher), FEAT-060 (biometric/integrity), FEAT-077 (node config)

## Public APIs / UI Surfaces

No new user-facing product feature beyond hardening unlock, chat send, node settings, invite links, and store/build pipelines. Errors: missing native plugin in release → hard fail; wrong PIN / lockout → timed backoff; pinned TLS fail → connection error.

## Security and Privacy

PIN remains cryptographic root for AEAD; biometrics are optional OS gate only. No PII; sealed blobs stay opaque; telemetry must never log PIN or plaintext. Certificate pins and backup policies documented with rotation/exclusion notes.

## Configuration, Limits, and TTLs

PIN lockout thresholds and Argon2id params per crypto-security residual risks; pin-set backup pins; clipboard pasteboard TTL on iOS. Exact numbers owned by each TASK.

## Testing

Device-lab seal/unseal and release fail-closed tests; `adb backup` / screenshot / MITM negative tests; unit tests for NodeConfig release HTTPS-only; architecture gates remain green.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (ADR-001 key storage); `_config/ffi-flutter-identity.md`
- Phase: `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md` (§5.5 evidence matrix — TASK-103)
- Audit: `stages/03_verify/output/mobile-security-audit.md`
- Index (promoted): `_config/sprints/16_MOBILE_MASVS_TASKS.md`
- Legacy draft checklist: `stages/03_verify/output/mobile-audit-tasks.md` (points here after promote)
- Tasks: TASK-087 … TASK-103 under `_config/tasks/`
- Network transport: `_config/security/mobile-network-transport.md` (TASK-102 / TASK-093 / TASK-090)
- Changelog: Unreleased items referencing FEAT-087 / TASK-087…103

## Progress (Sprint 13) — closed

- TASK-087…103 **Done** (see `_config/sprints/16_MOBILE_MASVS_TASKS.md`)
- Soft / human residuals (do **not** block FEAT engineering Done):
  - Device-lab rows (biometric, integrity, screenshot, HTTPS smoke)
  - iOS Xcode staticlib packaging soft gap (TASK-087)
  - Native SQLCipher mobile soft gap (TASK-097 / FEAT-047)
  - Auto-Wipe product-gated open (Phase 5 ⬜; lockout shipped)
  - Store / upload key / audit / legal: [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)/[#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13)

## How to Operate / Debug

Re-run findings against the audit verification bullets; confirm release APK/IPA has native seal/unseal symbols and non-debug signing; document waivers only under human review with risk acceptance. Do not claim store-ready MASVS L2 until human store/signing/audit residuals close.
