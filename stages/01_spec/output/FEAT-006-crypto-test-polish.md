# FEAT-006: Sprint 1 crypto test polish

**ID:** FEAT-006  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Sprint 1 crypto (identity, seal, mnemonic, Shamir, vault) already works in unit tests, but Week 4 requires end-to-end recovery confidence, a measurable key-generation budget (<2s), and automated checks that errors never leak secrets—so reviewers and future audits have harness-backed evidence of Definition of Done for Tasks 1.5.

## Behavior

Happy path: a contributor runs workspace tests (including integration tests under `crates/*/tests/`) and sees a full recovery cascade succeed (mnemonic and Shamir+guardian+vault) plus persistence round-trip through `IdentityKeyStore`. A performance assertion confirms `Identity::generate` completes well under 2 seconds on the CI host.

Edge cases: under-threshold Shamir fails; wrong PIN fails unseal; expired vault rejects deposits; forced crypto errors’ `Display`/`Debug` strings contain none of the injected secret material.

## Architecture

- Integration tests live beside crates (`crates/sovereign-crypto/tests/`, `crates/sovereign-storage/tests/`) per `_config/testing.md`.
- No new workspace crates. Crypto remains a leaf; storage may depend on crypto only.
- Timing assertions use wall-clock `Instant` in tests (not a separate bench crate dependency unless already present).

Dependencies: existing `sovereign-crypto`, `sovereign-storage`.

## Public APIs / UI Surfaces

No new public APIs. Tests exercise existing surfaces:

- `Identity::{generate,to_mnemonic,from_mnemonic,split_shares,combine_shares,seal_share,open_share,seal_with_pin,unseal_with_pin}`
- `RecoveryVault::{deposit,try_recover}`
- `IdentityKeyStore` via `MemoryIdentityStore`

Errors observed: typed `CryptoError` / `StorageError` only.

## Security and Privacy

Tests must never print or log secrets. Security tests assert error strings omit mnemonics, share bytes hex, and PIN material. Formal side-channel (timing/power) analysis remains an external audit item; this feature only automates secret non-leakage and Debug redaction regressions.

## Configuration, Limits, and TTLs

- Key generation budget: < 2 seconds per `Identity::generate` (Sprint 1 acceptance).
- Vault TTL exercised with short test durations (milliseconds), not the production 24h default.

## Testing

- Integration: recovery cascade; seal → memory store → unseal.
- Performance: `Identity::generate` duration assert.
- Security: error/`Debug` non-leakage for known secrets.
- Coverage: keep `sovereign-crypto` at 100% and workspace ≥80% under tarpaulin.

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md` §4.1–4.2
- Phase / sprint: `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.5
- Tasks: TASK-006
- Changelog: Unreleased item referencing FEAT-006

## How to Operate / Debug

1. `cargo test --workspace`
2. If a performance assert flakes on overloaded CI, re-run once; budget is 2s (orders of magnitude above normal).
3. Tarpaulin: `bash scripts/check_coverage.sh`
