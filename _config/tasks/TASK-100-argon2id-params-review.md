# TASK-100: Revisit Argon2id PIN KDF parameters

**ID:** TASK-100  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Threat-model note chooses keep / raise params with rationale
- [ ] Timing benchmarks on target mobile devices; UX still acceptable
- [ ] Document interaction with TASK-088 lockout (lockout remains required)
- [ ] Migration/versioning if params change (existing sealed blobs)
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** `crates/sovereign-crypto` master key derive + docs  
**Out:** replacing Argon2id; Dart-side KDF

## Dependencies

- Prefer TASK-088 lockout landed or scheduled first
- Native FFI path (TASK-087) for mobile to exercise new params

## Files and Crates

- `crates/sovereign-crypto/src/master.rs`
- `_config/crypto-security.md`

## Implementation Notes

Raising KDF alone is insufficient without lockout for short PINs.

## Test Plan

- Crypto unit tests; device timing bench notes

## Documentation Updates

- crypto-security; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code or documented accept-risk with rationale
- [ ] Benchmarks recorded
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
