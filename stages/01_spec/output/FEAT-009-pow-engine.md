# FEAT-009: Hash-based proof-of-work anti-spam engine

**ID:** FEAT-009  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Unsolicited message floods must be expensive for bots without punishing normal users. A local SHA-256 proof-of-work gate, with difficulty scaled by device speed, reputation, and recipient trust, lets clients attach a verifiable work token before stranger messaging—without collecting PII.

## Behavior

Happy path: the client benchmarks device hash throughput, computes a clamped difficulty from Phase 1 factors, solves a challenge by finding a nonce whose SHA-256 digest meets the target implied by difficulty, and attaches the solution. Recipients (or relays later) verify the solution against the same challenge and difficulty.

Edge cases and failure behavior:

- Difficulty is always clamped to `[100, 50000]`.
- Zero or invalid benchmark / factor inputs return `CryptoError::InvalidParameter`.
- Verification fails closed on wrong nonce, wrong difficulty, or truncated challenge.
- This feature does not implement rate-limit ledgers, spam reports storage, message-send integration, or Flutter UI.

## Architecture

Module `pow` inside `crates/sovereign-crypto` (historical `core/pow/` renamed per `_config/architecture.md`). No new workspace crate; keeps anti-spam hashing next to other leaf crypto primitives.

Data flow: factors → `calculate_pow_difficulty` → `u32` difficulty → `PowChallenge` + `solve` → `PowSolution` → `verify`.

Dependencies: `sha2` (already present). Challenge bytes are opaque caller-provided material (e.g. message hash); the crate does not invent network framing.

## Public APIs / UI Surfaces

```rust
use sovereign_crypto::pow::{
    benchmark_hashes_per_sec, calculate_pow_difficulty, PowChallenge, PowSolution,
};

let difficulty = calculate_pow_difficulty(2_000_000, 1_000_000, 1.0, 1.0)?;
assert!((100..=50_000).contains(&difficulty));
let challenge = PowChallenge::new(b"msg-id-or-hash");
let solution = PowSolution::solve(&challenge, 100)?; // low difficulty for tests
assert!(solution.verify(&challenge, 100));
```

Errors: `CryptoError::InvalidParameter` for bad factors or empty challenge.

## Security and Privacy

- PoW inputs must not include PII (phone, email, legal name). Use opaque IDs / message digests.
- Difficulty factors (reputation, trust) are scalars only—no raw spam-report content in this crate.
- Solutions are public; they prove work, not identity secrecy.

## Configuration, Limits, and TTLs

- `BASE_DIFFICULTY = 1000`
- Clamp: `MIN_DIFFICULTY = 100`, `MAX_DIFFICULTY = 50000`
- Formula: `final = clamp(BASE * reputation * trust / device_factor)` where `device_factor = device_benchmark / reference_benchmark`
- Reputation factor range guidance: `0.5..=5.0`; trust factor: `0.1..=1.0` (callers enforce product policy; API accepts finite positive `f64`)
- None for TTLs (rate windows are Task 2.4)

## Testing

- Unit tests for clamp bounds, determinism of verify, solve/verify round-trip at low difficulty
- Invalid parameter tests
- Coverage for `sovereign-crypto` remains 100%

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1 Modular Monolith)
- Phase / sprint: `_config/phases/01_PHASE_1_IDENTITY_TRUST.md` §1.4, `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.3
- Tasks: TASK-009
- Changelog: Unreleased item referencing FEAT-009

## How to Operate / Debug

1. `cargo test -p sovereign-crypto pow`
2. If solutions take too long on mid-range devices, lower product-side reputation/trust or raise device benchmark reference.
3. Never log full message plaintext alongside challenges in production.
