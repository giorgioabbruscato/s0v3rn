# TASK-074: In-chat media send and view

**ID:** TASK-074  
**Feature:** FEAT-074  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Wire file crypto/tiers/IPFS into conversation composer and bubbles so users can send and view media in-thread.

## Acceptance Criteria

- [x] Attach image/file within tier limits from composer
- [x] Progress UI for upload/download
- [x] Peer can open/decrypt in-thread viewer
- [x] Oversize and expired states handled safely
- [x] Tests/fixtures without requiring real camera roll in CI
- [x] FEAT/TASK-074 Done; CHANGELOG

## Scope

**In**

- Picker, bubble, viewer; tier enforcement UX
- Reuse FEAT-031–035/049

**Out**

- Voice notes (Wave B); full gallery app; stories

## Files and Crates

- `mobile/lib/chat/media/`
- Existing file FFI / IPFS client paths

## Implementation Notes

1. Thumbnails only after local decrypt or sealed cache.
2. Honor mute/block for inbound media display rules from FEAT-075 when present.

## Test Plan

- Unit: tier gate; bubble states
- E2E/manual: Small-tier image 1:1

## Documentation Updates

- Promote FEAT/TASK-074; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
