# TASK-005: Shamir N=5 K=3 shares and recovery vault

**ID:** TASK-005  
**Feature:** FEAT-005  
**Sprint:** Sprint 1  
**Status:** Done  

## Goal

Implement GF(256) Shamir split/combine of identity master entropy (default N=5, K=3), guardian AEAD seal/open for shares, and a 24h TTL local recovery vault.

## Acceptance Criteria

- [x] 2 shares → combine fails; 3 shares → same `public_id`
- [x] Sealed share cannot be opened with the wrong X25519 secret
- [x] `RecoveryVault` with 24h TTL expires and clears deposited shares
- [x] Typed errors; no share bytes in error strings
- [x] Crypto 100% coverage maintained

## Scope

**In:** Shamir split/combine, guardian seal, local vault TTL  
**Out:** Network guardian protocol, security questions UI, server-side vault

## Files and Crates

`crates/sovereign-crypto/src/{shamir,guardian,vault}.rs`, FEAT-005, TASK-005, CHANGELOG

## Implementation Notes

Prefer a maintained GF(256) Shamir crate (e.g. `sharks`). Guardian seal: ephemeral X25519 + ChaCha20-Poly1305. Vault uses `std::time` for expiry.

## Test Plan

TDD for threshold, wrong-guardian, and expiry paths.

## Documentation Updates

FEAT-005, TASK-005, CHANGELOG, rustdoc.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
