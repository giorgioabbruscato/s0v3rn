# FEAT-002: Cryptographic identity generation

**ID:** FEAT-002  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Users must obtain a SovereignChat identity without email, phone, or password. The product promise is “user = private key.” Without local Ed25519/X25519 key generation and a stable public ID, no later messaging, trust, or recovery features can ship.

## Behavior

Happy path: the client calls `Identity::generate()` offline. The crate produces an Ed25519 signing keypair, a paired X25519 key-exchange keypair, and a public ID of the form `Sov_` + Base58Check(Ed25519 verifying key bytes). The public ID length is between 45 and 55 characters inclusive. Distinct generations produce distinct public IDs with overwhelming probability.

Edge cases and failure behavior:

- Generation uses the OS CSPRNG only; if the OS RNG is unavailable, generation fails with a typed error that does not include key material.
- Encoding or length invariants failing after generation is treated as an internal error (should not occur in production).
- Private keys must not appear in `Debug`/`Display` output or logs.
- This feature does not cover OS keychain persistence, BIP-39 recovery, or Shamir shares (later tasks).

## Architecture

Crate: `crates/sovereign-crypto` (workspace member). No dependency on other `sovereign-*` crates, `server`, or UI frameworks.

Data flow: local `Identity::generate()` → CSPRNG → Ed25519 + X25519 key material held in memory → public ID string derived from verifying key → caller may later persist via platform keychain (out of scope here).

Dependencies: Rust edition 2021 workspace; `ed25519-dalek`, `x25519-dalek`, `bs58` (checksum), `rand`/`rand_core` with OsRng, `zeroize`, `thiserror`. Historical sprint text naming `sovereignchat-crypto` or `core/crypto/` is superseded by `_config/architecture.md` canonical names.

## Public APIs / UI Surfaces

```rust
use sovereign_crypto::Identity;

let identity = Identity::generate()?;
assert!(identity.public_id().starts_with("Sov_"));
let len = identity.public_id().len();
assert!((45..=55).contains(&len));
```

Observable errors: `CryptoError` variants for RNG failure and internal invariant violations. Callers never receive plaintext private keys via error messages.

UI: none in this feature (Rust API only; Flutter/Tauri consume via FFI later).

## Security and Privacy

- CSPRNG only for all key material.
- Private keys zeroized on drop; never logged.
- No PII; public ID is derived only from the public verifying key.
- Constant-time comparison helpers for secret bytes where the API exposes equality of secrets (future signing/verify paths).

## Configuration, Limits, and TTLs

None. Key generation is unbounded locally; performance target: under 2 seconds on mid-range devices (Phase 1).

## Testing

- Unit tests in `crates/sovereign-crypto` for prefix, length bounds, uniqueness across many generations, and fail-secure `Debug`.
- Coverage for `sovereign-crypto` must remain 100% (`cargo tarpaulin` / `scripts/check_coverage.sh`).
- Property: round-trip Base58Check decode of the payload embedded in `public_id` matches the verifying key bytes.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1 Modular Monolith crate layout, §4.2 Cryptographic Identity)
- Phase / sprint: `_config/phases/01_PHASE_1_IDENTITY_TRUST.md`, `_config/sprints/07_SPRINT_1_TASKS.md` (Task 1.1)
- Tasks: TASK-002
- Changelog: Unreleased item referencing FEAT-002

## How to Operate / Debug

1. Run `cargo test -p sovereign-crypto`.
2. Inspect `identity.public_id()` only; never print the `Identity` struct in production logs.
3. If generation fails, check OS entropy / sandbox restrictions; do not retry with a non-crypto RNG.
4. Confirm architecture with `python3 scripts/validate_architecture.py`.
