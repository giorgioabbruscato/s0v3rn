# FEAT-012: PoW-protected message send path (`sovereign-protocol`)

**ID:** FEAT-012  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Anti-spam PoW and stranger rate limits must run on the send path before a message leaves the device. Without a protocol-layer send API, Tasks 2.3–2.4 cannot satisfy Sprint 2 Task 2.6.

## Behavior

Happy path: caller builds an outbound plaintext payload + opaque peer id + PoW factors. `MessageSender::send_to_stranger` records the send in the rate limiter (applying progressive delay metadata), solves PoW for a challenge derived from the payload digest, and returns a `PowProtectedEnvelope` ready for the network layer.

Edge cases: empty peer/payload → error; rate-limit delay > 0 is returned (caller sleeps); invalid difficulty factors → error. No network I/O in this crate.

## Architecture

New workspace crate `crates/sovereign-protocol` depending only on `sovereign-crypto` (Allowed edges). Module `send` wires `pow` + `antispam`.

## Public APIs / UI Surfaces

```rust
use sovereign_protocol::send::{MessageSender, SendRequest, PowProtectedEnvelope};
```

## Security and Privacy

- Peer IDs and challenges must be opaque (no PII).
- Envelope includes PoW solution + ciphertext placeholder bytes (plaintext sealed later by crypto protocol FEAT).

## Configuration, Limits, and TTLs

Uses FEAT-009/010 constants. Calibration notes in `_config/pow-calibration.md`.

## Testing

Unit tests for send success, empty rejection, PoW verify round-trip, rate-limit delay above 50. Coverage ≥80% for protocol crate; crypto remains 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.6
- Tasks: TASK-012
- Changelog: FEAT-012

## How to Operate / Debug

1. `cargo test -p sovereign-protocol`
2. Read `_config/pow-calibration.md` for difficulty tuning.
