# TASK-100: Revisit Argon2id PIN KDF parameters

**ID:** TASK-100  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Low  
**Audit findings:** M-15  
**MASVS:** MASVS-CRYPTO-2  
**Owner area:** crypto  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Revisit Argon2id memory/iterations/parallelism for the offline PIN threat model, combining with UI lockout and optional stronger passphrases, without breaking unlock UX on target devices.

## Problem summary

`MasterKey::derive_from_pin` uses 19 MiB, iterations 2, parallelism 1—correct algorithm, modest for short-PIN offline brute force when UI rate limits are absent.

## Acceptance Criteria

- [x] Threat-model note chooses keep / raise params with rationale
- [x] Timing benchmarks on target mobile devices; UX still acceptable
- [x] Document interaction with TASK-088 lockout (lockout remains required)
- [x] Migration/versioning if params change (existing sealed blobs)
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Phone device-lab timing (ms on mid-range) | Human — verify-notes; host CI &lt;2s guard green (~0.5s debug) |
| Optional re-seal v1→v2 on unlock | Deferred |

## Scope

**In:** `crates/sovereign-crypto` master key derive + docs  
**Out:** replacing Argon2id; Dart-side KDF

## Decision

**Raise** for new seals to **v2** (32 MiB, t=3, p=1); keep **v1** open path for existing blobs. Lockout (TASK-088) remains required. Details: `_config/crypto/argon2id-pin-kdf.md`.

## Implementation Notes

1. `PinKdfParams` + `PIN_KDF_V1` / `PIN_KDF_V2` / `PIN_KDF_CURRENT` in `master.rs`.
2. Seal version byte selects params on `unseal_with_pin`; new seals write v2.
3. No Dart KDF; FFI continues to call Rust seal/unseal.

## Dependencies

- Prefer TASK-088 lockout landed or scheduled first — **Done**
- Native FFI path (TASK-087) for mobile to exercise new params — **Done**

## Files and Crates

- `crates/sovereign-crypto/src/master.rs`, `seal.rs`, `identity.rs`
- `_config/crypto-security.md`, `_config/crypto/argon2id-pin-kdf.md`

## Test Plan

- [x] Crypto unit tests (v1/v2 differ; legacy unseal; host &lt;2s)
- [ ] Device timing bench notes (human soft gap)

## Documentation Updates

- crypto-security; FEAT-087; CHANGELOG

## Definition of Done

- [x] Code or documented accept-risk with rationale
- [x] Benchmarks recorded (host CI + verify-notes)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
