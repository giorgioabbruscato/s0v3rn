# FEAT-008: Pairwise safety number (emoji + checksum)

**ID:** FEAT-008  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Users must verify they are talking to the intended peer without trusting the server. A deterministic, human-comparable safety number (emoji fingerprint + short checksum) lets two devices confirm matching identity keys in person, over video, or via QR later—without exposing private keys or collecting PII.

## Behavior

Happy path: given two Ed25519 verifying keys (32 bytes each), the client computes a canonical pairwise safety number: six emoji drawn from a fixed 2048-entry dictionary plus a four-digit decimal checksum. The same unordered pair of keys always yields the same safety number on every device.

Edge cases and failure behavior:

- Key order does not matter: `generate(A, B) == generate(B, A)` by sorting the two public-key byte arrays lexicographically before hashing.
- Inputs that are not exactly 32 bytes each return `CryptoError::InvalidParameter` without logging key material.
- Identical keys (`A == B`) are allowed (self-check); still produce a deterministic result.
- This feature does not implement Flutter UI, QR encoding, video/audio channels, or TOFU state (later Sprint 2 tasks).

## Architecture

Crate: `crates/sovereign-crypto` module `safety` (plus embedded `emoji_dictionary.txt`). No new workspace crate. Matches Phase 1 §1.3 and Sprint 2 Task 2.1; historical `core/crypto/safety.rs` path is superseded by the canonical crate layout in `_config/architecture.md`.

Data flow: caller supplies two verifying-key byte arrays → canonical sort → `HMAC-SHA512` with key `SovereignChat_v3` over `pk_lo || pk_hi` → derive six 11-bit dictionary indices and a 4-digit checksum → `SafetyNumber { emoji, digits }`.

Dependencies: existing `sha2` / add workspace `hmac`; dictionary is a static 2048-line UTF-8 resource compiled into the crate.

## Public APIs / UI Surfaces

```rust
use sovereign_crypto::{Identity, SafetyNumber};

let alice = Identity::generate()?;
let bob = Identity::generate()?;
let safety = SafetyNumber::generate(&alice.verifying_key_bytes(), &bob.verifying_key_bytes())?;
assert_eq!(safety.emoji().len(), 6);
assert_eq!(safety.digits().len(), 4);
assert!(safety.digits().chars().all(|c| c.is_ascii_digit()));
```

Observable errors: `CryptoError::InvalidParameter` for wrong key lengths. UI: none in this feature (Rust API only).

## Security and Privacy

- Inputs are public verifying keys only; never accept or hash private keys.
- Domain-separated HMAC (`SovereignChat_v3`) prevents cross-protocol reuse of the MAC.
- No PII; safety numbers are derived solely from public keys.
- Do not treat emoji display as a substitute for private-key secrecy; this is an authenticity aid for humans.

## Configuration, Limits, and TTLs

- Dictionary size: 2048 (fixed; indices are 11 bits).
- Emoji count: 6. Digit checksum: 0000–9999 (4 ASCII digits, zero-padded).
- Version string / HMAC key: `SovereignChat_v3` (breaking change requires a new FEAT / version bump).
- None for TTLs.

## Testing

- Determinism and order-independence unit tests.
- Length and digit-charset invariants.
- Different key pairs produce different safety numbers with high probability (many random pairs).
- Collision-resistance smoke: many distinct pairs do not collide (not a formal proof).
- Coverage for `sovereign-crypto` remains 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1 Modular Monolith, §4.2 Cryptographic Identity)
- Phase / sprint: `_config/phases/01_PHASE_1_IDENTITY_TRUST.md` §1.3, `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.1
- Tasks: TASK-008
- Changelog: Unreleased item referencing FEAT-008

## How to Operate / Debug

1. Run `cargo test -p sovereign-crypto safety`.
2. Compare `SafetyNumber::display()` / emoji+digits strings across devices; mismatch means verifying keys differ.
3. If dictionary or version string changes, bump protocol version and treat as incompatible fingerprints.
4. Confirm gates with `python3 scripts/validate_architecture.py` and `scripts/check_documentation.py`.
