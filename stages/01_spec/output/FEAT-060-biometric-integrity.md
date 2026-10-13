# FEAT-060: Mobile biometric + integrity gates

**ID:** FEAT-060  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Sprint 9 Task 9.4: biometric unlock on supported devices plus jailbreak/root integrity gates with clear fail UX and PIN/secure-element fallback.

## Behavior

Happy path: biometric unlock opens sealed identity; integrity fail blocks with clear copy; PIN fallback remains.

## Architecture

Builds on mobile sealed-identity store (FEAT-051) and Phase 5 key hierarchy. Platform plugins only for biometric/integrity signals; crypto stays in Rust FFI.

## Public APIs / UI Surfaces

Unlock sheet, integrity fail screen, settings toggle (when implemented).

## Security and Privacy

No biometric templates leave the device; integrity signals are local; never log PIN or sealed blobs.

## Configuration, Limits, and TTLs

Document per-OS capability matrix at implement time.

## Testing

- Unit/widget for fallback paths; device-lab notes for biometric/integrity

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-060
- Roadmap Task 9.4

## How to Operate / Debug

1. Promote TASK-060 when starting Task 9.4.
2. Prefer local device lab; no cloud attestation service required for MVP.
