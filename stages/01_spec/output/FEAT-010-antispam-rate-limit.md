# FEAT-010: Stranger rate limiting and spam-report difficulty boost

**ID:** FEAT-010  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

PoW alone is not enough: a bot farm can still spray strangers if each message only costs a second of hash work. Clients need a local stranger-message budget (50/hour with progressive delay) and a spam-report accumulator that multiplies PoW difficulty after community confirmation—without storing PII.

## Behavior

Happy path: when sending to a stranger, the client records an opaque peer key in a sliding one-hour window. At or below 50 sends/hour, no extra delay. Beyond 50, progressive delay grows. Five distinct opaque reporters against one peer yield a 10× difficulty multiplier for PoW. A basic behavioral fingerprint hashes coarse timing features into a non-reversible digest for later analysis hooks.

Edge cases:

- Empty peer / reporter IDs → `CryptoError::InvalidParameter`.
- Reports are idempotent per (reporter, reportee) pair (one vote each).
- Clock is caller-supplied (`Instant`) for testability; no wall-clock PII.
- No network transport, UI, or persistent database in this feature.

## Architecture

Module `antispam` in `crates/sovereign-crypto` (alongside `pow`). Historical `core/antispam/` path superseded by canonical crate layout. Network/server enforcement is a later sprint.

## Public APIs / UI Surfaces

```rust
use std::time::{Duration, Instant};
use sovereign_crypto::antispam::{SpamReportBook, StrangerRateLimiter};

let mut limiter = StrangerRateLimiter::new();
let decision = limiter.record_send(b"peer-opaque", Instant::now())?;
assert!(decision.delay().is_zero() || decision.count() > 50);

let mut book = SpamReportBook::new();
for r in 0..5u8 {
    book.report(&[r], b"accused")?;
}
assert_eq!(book.difficulty_multiplier(b"accused"), 10.0);
```

## Security and Privacy

- Peer/reporter identifiers must be opaque (public IDs or digests)—never phone/email.
- Behavioral fingerprint is one-way (SHA-256); do not reverse or log raw timing arrays in production.
- No PII retention in this module.

## Configuration, Limits, and TTLs

- Window: 1 hour. Soft threshold: 50 stranger messages / window.
- Progressive delay: `0` at ≤50; else `(count - 50) * 200ms` capped at 30s.
- Community confirmation: 5 unique reporters → multiplier `10.0`; else `1.0`.
- None for long-term retention (in-memory only here).

## Testing

Unit tests for threshold delay, window expiry, report uniqueness, multiplier, fingerprint determinism. Crypto coverage remains 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Phase / sprint: `_config/phases/01_PHASE_1_IDENTITY_TRUST.md` §1.4, `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.4
- Tasks: TASK-010
- Changelog: FEAT-010

## How to Operate / Debug

1. `cargo test -p sovereign-crypto antispam`
2. If legitimate users hit delays, inspect stranger classification upstream (not this module).
3. Reset in-memory limiters on process restart (persistence is out of scope).
