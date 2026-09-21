# TASK-003: Seal identity and OS keystore persistence

**ID:** TASK-003  
**Feature:** FEAT-003  
**Sprint:** Sprint 1  
**Status:** Done  

## Goal

Add AEAD seal/unseal of identity master entropy under a PIN-derived master key in `sovereign-crypto`, and introduce `sovereign-storage` with `IdentityKeyStore` (memory + desktop OS keyring) per ADR-001.

## Acceptance Criteria

- [x] `MasterKey::derive_from_pin` + `Identity::seal` / `Identity::unseal` round-trip preserves `public_id`
- [x] Wrong master key fails unseal without leaking secrets in the error string
- [x] `MemoryIdentityStore` save/load/delete works
- [x] `OsKeyringStore` persists sealed bytes under a service/account key (desktop)
- [x] `sovereign-crypto` does not depend on `keyring` or UI crates
- [x] Architecture and documentation scripts pass; crypto coverage remains 100%

## Scope

**In**

- Crypto seal APIs; `sovereign-storage` trait + memory + keyring backends; docs/CHANGELOG

**Out**

- Flutter iOS Keychain / Android Keystore plugins (FFI follow-up implementing `IdentityKeyStore`)
- Full biometric UI prompts (unlock modeled as MasterKey availability)

## Files and Crates

`crates/sovereign-crypto` (seal/master modules), `crates/sovereign-storage/**`, workspace `Cargo.toml`, FEAT-003/TASK-003/ADR-001, `CHANGELOG.md`

## Implementation Notes

Follow ADR-001. TDD. Use AES-256-GCM or ChaCha20-Poly1305 with CSPRNG nonce. Argon2id or PBKDF2 for PIN KDF with fixed v1 parameters.

## Test Plan

Red-green seal tests; wrong-key test; memory store tests; optional `#[ignore]` OS keyring test.

## Documentation Updates

FEAT-003, TASK-003, ADR-001, CHANGELOG, rustdoc.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
