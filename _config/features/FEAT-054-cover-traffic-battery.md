# FEAT-054: Cover-traffic battery profiling

**ID:** FEAT-054  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Cover modes (FEAT-019) document nominal battery impact fractions, but Sprint 8 needs drain vs privacy tradeoffs before beta defaults are locked.

## Behavior

Happy path: profile Max/Balanced/Power/Off via synthetic harness (host/CI) and optional device batterystats methodology; document drain vs privacy; ship `CoverPolicy::beta_default()` (Balanced + wifi_only); no PII in artifacts.

## Architecture

`crates/sovereign-network/src/battery_profile.rs` + `scripts/cover_battery_profile.sh`. Soft gap: real Android/iOS Energy Log when no device — methodology in report.

## Public APIs / UI Surfaces

- `profile_all_modes()`, `recommended_beta_policy()`, `CoverPolicy::beta_default()`
- Report: `stages/03_verify/output/cover-battery-profile.md`

## Security and Privacy

No PII in profiling artifacts; cover blobs remain onion-sized opaque bytes.

## Configuration, Limits, and TTLs

Beta default: Balanced, `wifi_only=true`, battery gate ≥20% unchanged.

## Testing

- `cargo test -p sovereign-network battery_profile`
- `./scripts/cover_battery_profile.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-054
- Prior: FEAT-019
- Evidence: `stages/03_verify/output/verify-notes-feat-054.md`
- Soft gap (device Energy Log): [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10)

## How to Operate / Debug

1. `./scripts/cover_battery_profile.sh`
2. Optional: attach device and follow methodology in `cover-battery-profile.md`
3. Never log cover payload contents or user identifiers.
