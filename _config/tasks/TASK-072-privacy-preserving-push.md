# TASK-072: Privacy-preserving push and desktop notifications

**ID:** TASK-072  
**Feature:** FEAT-072  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Implement wake-only mobile push registration/dispatch and desktop notifications per ADR-003, with local decrypt before any message content is shown.

## Acceptance Criteria

- [x] Client registers opaque push token with home node
- [x] Provider payload contains no message body / server display names
- [x] Background wake → fetch → local notification (or generic “New message”)
- [x] Permission denied → polling-only mode documented in UI
- [x] Mute (FEAT-075) suppresses notifications when available
- [x] Unit test asserts payload allowlist; FEAT/TASK-072 Done; CHANGELOG

## Scope

**In**

- Push register API + dispatch hook
- Flutter permission/register path
- Desktop OS notification hook (may land with FEAT-076)

**Out**

- Read receipts; plaintext preview push; rich sender analytics

## Files and Crates

- `server/src/` push register/dispatch
- `mobile/lib/` notifications settings
- `desktop/` notification bridge
- ADR-003

## Implementation Notes

1. Accept ADR-003 before implement.
2. TDD payload builder first (forbid body fields).
3. Rate-limit wakes; align FEAT-010 spam concerns.

## Test Plan

- Unit: payload minimization
- Integration: mock provider receives wake-only
- Manual: background receive on device

## Documentation Updates

- Promote FEAT/TASK-072 + ADR-003; CHANGELOG; ops notes for FCM/APNs keys (no secrets in git)

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
