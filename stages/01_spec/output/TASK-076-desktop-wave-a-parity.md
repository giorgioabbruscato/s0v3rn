# TASK-076: Desktop Wave A parity (Tauri)

**ID:** TASK-076  
**Feature:** FEAT-076  
**Sprint:** Post-M6 Wave A  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver Tauri desktop feature parity for FEAT-070–075 against a self-hosted node, including desktop notifications under ADR-003.

## Acceptance Criteria

- [ ] Desktop app builds (FEAT-069 path) and unlocks identity
- [ ] Conversation UI, invite, delivery/outbox, media, mute/block/report work vs operator node
- [ ] Desktop notifications follow wake/local-content rules
- [ ] Node URL settings work (FEAT-077)
- [ ] Smoke script/checklist recorded; FEAT/TASK-076 Done; CHANGELOG
- [ ] Emergency web elevation still Out

## Scope

**In**

- Tauri UI surfaces for Wave A behaviors
- Shared Rust client logic reuse

**Out**

- Full browser chat (Wave B); stories/calls/bots

## Files and Crates

- `desktop/`
- Shared crates as used by mobile FFI
- Scripts for desktop smoke

## Implementation Notes

1. Land after or in parallel with mobile 070–075; share protocol code.
2. Block Done on FEAT-069 if build is still broken — document residual.
3. No JS crypto for identity/messages.

## Test Plan

- CI/build smoke where possible
- Manual checklist mirroring mobile Wave A

## Documentation Updates

- Promote FEAT/TASK-076; CHANGELOG; desktop README pointers

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
