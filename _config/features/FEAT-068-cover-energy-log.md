# FEAT-068: Cover-traffic Energy Log on device

**ID:** FEAT-068  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Soft gap (agent-blocked)

| Residual | Why | Tracker |
|----------|-----|---------|
| Real Android batterystats / iOS Energy Log | No physical device / farm on engineering host | [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) |

**Do not mark Done** from Simulator/synthetic alone. Agent-doable prep: methodology + synthetic harness green + promoted FEAT/TASK + device result template in verify-notes.

## Problem / User Value

FEAT-054 shipped a synthetic host/CI cover-traffic battery profile and beta default (`CoverPolicy::beta_default()` = Balanced + wifi_only), with real Android/iOS Energy Log deferred to [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10). Device evidence is needed to confirm or adjust beta defaults before trusting drain vs privacy guidance on real hardware.

## Behavior

Happy path: profile Max/Balanced/Power/Off (or documented subset) on physical Android via `adb shell dumpsys batterystats` and/or iOS via Xcode Energy Log / Instruments; fixed window ≥15 min, screen-off, Wi-Fi on for wifi_only; record mode + relative % delta only; update `stages/03_verify/output/cover-battery-profile.md` (or sibling); confirm or adjust `CoverPolicy::beta_default()`; close or update #10.

Edge cases:

- Only one OS available → Done for that OS; note residual on #10.
- Simulator/emulator only → not acceptable for Done claims.
- Device evidence contradicts synthetic ranking → document and change default with rationale.

## Architecture

Builds on `crates/sovereign-network` cover policy / `battery_profile.rs` and `scripts/cover_battery_profile.sh` (FEAT-019 / FEAT-054). Mobile install path from FEAT-044/051. No PII instrumentation.

## Public APIs / UI Surfaces

- `CoverPolicy::beta_default()`, `profile_all_modes()`, `recommended_beta_policy()`
- Report: `stages/03_verify/output/cover-battery-profile.md` (+ device section)
- Optional: `./scripts/cover_battery_profile.sh` remains for synthetic

## Security and Privacy

No PII in profiling artifacts; cover blobs remain onion-sized opaque bytes; never log payload contents or user identifiers; record mode names and relative energy only.

## Configuration, Limits, and TTLs

Current beta default until evidence says otherwise: Balanced, `wifi_only=true`, battery gate ≥20%. Window ≥15 min per mode.

## Testing

- Device Energy Log / batterystats methodology
- `cargo test -p sovereign-network battery_profile`
- `./scripts/cover_battery_profile.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.3; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-068
- Prior: FEAT-054; methodology in `stages/03_verify/output/cover-battery-profile.md`
- Tracker: [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10)
- Changelog: Unreleased item referencing FEAT-068 (after implement)

## How to Operate / Debug

1. Follow methodology section in `cover-battery-profile.md`.
2. Android: batterystats before/after; iOS: Energy Log on device.
3. Append device results; keep synthetic table.
4. If changing defaults, update code + tests + report together.
