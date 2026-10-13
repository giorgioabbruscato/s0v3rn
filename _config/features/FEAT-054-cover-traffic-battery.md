# FEAT-054: Cover-traffic battery profiling

**ID:** FEAT-054  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Cover modes (FEAT-019) document nominal battery impact fractions, but Sprint 8 needs real Android/iOS drain vs privacy tradeoffs before beta defaults are locked.

## Behavior

Happy path: profile Max/Balanced/Power/Off on device or device farm; document drain vs privacy; tune or document recommended beta defaults; no PII in artifacts.

Edge cases: low battery gate (<20%) already disables cover (FEAT-019); simulator may soft-gap real drain → host/CI path + issues.

## Architecture

Builds on `crates/sovereign-network/src/cover.rs` + Flutter mobile power hooks. Local device/farm only; no cloud prod profiling.

## Public APIs / UI Surfaces

- Profiling script/checklist under `scripts/` or `mobile/`
- Report in `stages/03_verify/output/`

## Security and Privacy

No PII in profiling artifacts; cover blobs remain onion-sized opaque bytes.

## Configuration, Limits, and TTLs

Existing `CoverPolicy` battery/Wi-Fi gates; document recommended beta mode.

## Testing

- Device/farm drain runs where hardware available
- Unit regression for cover gates remains green
- Soft gap: host without devices → document methodology + CI waiver

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Sprint 8 Task 8.2
- Tasks: TASK-054
- Prior: FEAT-019

## How to Operate / Debug

1. Implement TASK-054 profiling harness/docs.
2. Prefer real devices; record soft gaps honestly.
3. Never log cover payload contents or user identifiers.
