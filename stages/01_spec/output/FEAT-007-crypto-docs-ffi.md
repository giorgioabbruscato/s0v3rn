# FEAT-007: Sprint 1 crypto documentation and Flutter FFI contract

**ID:** FEAT-007  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Sprint 1 Task 1.6 requires API documentation, usage examples, a security considerations write-up, and Flutter FFI binding documentation so mobile/desktop engineers can integrate without reimplementing crypto in Dart—and without shipping empty stub crates before a Flutter tree exists.

## Behavior

Happy path: a new engineer reads crate rustdoc plus `_config/crypto-security.md` and `_config/ffi-flutter-identity.md`, copies the documented call patterns, and understands which types must stay in Rust (via FFI) versus which opaque bytes cross the boundary.

Edge cases: docs explicitly forbid Dart cryptography libraries listed in `validate_architecture.py`; document that iOS Keychain / Android Keystore backends implement `IdentityKeyStore` in a future mobile task, not in this feature.

## Architecture

- Authoritative product docs: this FEAT + linked TASK
- Stable references: `_config/crypto-security.md`, `_config/ffi-flutter-identity.md`
- Code docs: `//!` / `///` on `sovereign-crypto` and `sovereign-storage` public surfaces (already `#![deny(missing_docs)]` on crypto)
- No new crates; no `mobile/` scaffold unless a later TASK requires it

## Public APIs / UI Surfaces

Documented (not newly invented) surfaces:

- Rust: `Identity`, `MasterKey`, `SealedIdentity`, `RecoveryShare`, `RecoveryVault`, `IdentityKeyStore`
- Planned FFI: thin Dart bindings that call Rust for generate/seal/unseal/mnemonic/shares; Dart holds only `public_id` strings and opaque sealed blobs

Errors: typed Result mapping to FFI error codes without secret payloads.

## Security and Privacy

Crypto-security doc restates CSPRNG, zeroize, no secret logging, PIN KDF, AEAD seal, Shamir thresholds, vault TTL. FFI doc states private keys never enter Dart heap as usable key objects.

## Configuration, Limits, and TTLs

Documented defaults: Argon2id v1 PIN params (see rustdoc), Shamir N=5/K=3, vault TTL 24h, public ID length 45–55.

## Testing

Documentation completeness via `scripts/check_documentation.py`. Existing unit/integration tests cover the APIs described. No Flutter tests until `mobile/` exists.

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md` §4.1–4.2, client stack decision (Flutter + Rust FFI)
- Phase / sprint: `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.6
- Tasks: TASK-007
- Changelog: Unreleased item referencing FEAT-007

## How to Operate / Debug

1. `cargo doc -p sovereign-crypto -p sovereign-storage --no-deps --open`
2. Read `_config/crypto-security.md` and `_config/ffi-flutter-identity.md`
3. Run `python3 scripts/check_documentation.py`
