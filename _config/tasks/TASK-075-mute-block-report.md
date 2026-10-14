# TASK-075: Mute, block, and in-app report

**ID:** TASK-075  
**Feature:** FEAT-075  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add user-facing mute, block, and report actions backed by local ID lists and FEAT-010 spam-report signals — no plaintext moderation uploads.

## Acceptance Criteria

- [x] Mute suppresses notifications for that conversation
- [x] Block refuses outbound and hides/rejects inbound from that ID
- [x] Report submits opaque spam signal (FEAT-010); no message body attached
- [x] Blocked list UI shows crypto IDs / local labels only
- [x] Tests cover mute/block/report payload assertions; FEAT/TASK-075 Done; CHANGELOG

## Scope

**In**

- Conversation safety actions + blocked list
- Local sealed prefs for mute/block

**Out**

- Server-side social graph; human moderator plaintext queue; group “admin deletes everyone’s history”

## Files and Crates

- `mobile/lib/chat/` safety actions
- FEAT-010 antispam report client path

## Implementation Notes

1. Assert report payload has no plaintext body in tests.
2. Integrate with FEAT-072 notification suppressor.

## Test Plan

- Unit: mute/block state; report payload allowlist
- Manual: report + difficulty path if harness allows

## Documentation Updates

- Promote FEAT/TASK-075; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
