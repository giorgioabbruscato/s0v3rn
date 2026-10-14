# TASK-073: Delivery status and offline send queue UX

**ID:** TASK-073  
**Feature:** FEAT-073  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Surface `pending | sent | delivered | failed` on outbound messages and persist an offline outbox with retry, using existing ACK/delivered signals — no read receipts.

## Acceptance Criteria

- [x] Outbound messages show delivery progression in thread UI
- [x] Offline compose enqueues; auto-retry on reconnect; manual retry/delete
- [x] Outbox survives app kill (sealed local store)
- [x] No read-receipt or typing API introduced
- [x] State-machine tests green; FEAT/TASK-073 Done; CHANGELOG

## Scope

**In**

- Flutter status ticks + outbox controller
- Wiring to FEAT-017 ACK / FEAT-038 delivered

**Out**

- Read receipts; typing; per-member group read aggregation as social presence

## Files and Crates

- `mobile/lib/chat/`
- Local sealed store / outbox
- Server ACK paths as already shipped

## Implementation Notes

1. Define explicit mapping from ACK events → UI states in code comments/docs.
2. Cap outbox size; stop retry after message TTL.

## Test Plan

- Unit: state transitions; queue persistence mock
- Integration: network down/up delivery

## Documentation Updates

- Promote FEAT/TASK-073; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
