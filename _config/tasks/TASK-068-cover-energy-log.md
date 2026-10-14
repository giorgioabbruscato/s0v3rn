# TASK-068: Sprint 11 Task 11.3 — Cover-traffic Energy Log on device

**ID:** TASK-068  
**Feature:** FEAT-068  
**Sprint:** Sprint 11  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Soft gap

Physical device Energy Log required — see FEAT-068 soft-gap table and `stages/03_verify/output/verify-notes-feat-068.md`. Synthetic harness + methodology Done; **Status stays Proposed**.

## Goal

Obtain real Android and/or iOS Energy Log evidence for cover-traffic modes, confirm or adjust `CoverPolicy::beta_default()`, and close [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10).

## Acceptance Criteria

- [ ] Real Android `batterystats` and/or iOS Energy Log recorded (≥15 min windows; mode + % delta only)
- [ ] `cover-battery-profile.md` updated with device section
- [ ] `CoverPolicy::beta_default()` confirmed or adjusted with tests
- [ ] Synthetic harness still green; no PII
- [ ] [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) closed or updated
- [ ] FEAT/TASK-068 Status Done; CHANGELOG cites FEAT-068

## Scope

**In**

- Device profiling per FEAT-054 methodology
- Report updates; optional default policy code change
- Script docs if needed for adb/Instruments steps

**Out**

- Camera/study soft gaps (066/067)
- Tauri WebView (069)
- Claiming Done from Simulator alone

## Files and Crates

- `crates/sovereign-network/src/battery_profile.rs` (if defaults change)
- `scripts/cover_battery_profile.sh`
- `stages/03_verify/output/cover-battery-profile.md`
- `stages/03_verify/output/verify-notes-feat-068.md` (new)

## Implementation Notes

1. Promote FEAT/TASK-068 after review.
2. Prefer both Android and iOS; one platform minimum.
3. TDD if changing `beta_default()`; otherwise evidence-first.

## Test Plan

- Device methodology
- `cargo test -p sovereign-network battery_profile`
- `./scripts/cover_battery_profile.sh`

## Documentation Updates

- Promote FEAT/TASK-068; report; CHANGELOG; #10; Roadmap Task 11.3

## Definition of Done

- [ ] Device evidence recorded
- [ ] Tests green (including any policy change)
- [ ] Coverage meets harness if code changed
- [ ] Feature/task docs in `_config/` after promote
- [ ] `CHANGELOG.md` Unreleased lists FEAT-068
- [ ] Architecture + documentation scripts pass
