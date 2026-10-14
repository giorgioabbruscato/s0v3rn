# TASK-076: Desktop Wave A parity (Tauri)

**ID:** TASK-076  
**Feature:** FEAT-076  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deliver Tauri desktop feature parity for FEAT-070–075 against a self-hosted node, including desktop notifications under ADR-003.

## Acceptance Criteria

- [x] Desktop app builds (FEAT-069 path) and unlocks identity — Rust smoke + identity Done; full `tauri build` residual soft gap FEAT-069/#12
- [x] Conversation UI, invite, delivery/outbox, media, mute/block/report work vs operator node — via `wave_a::Shell` + thin HTML; media parity is soft (mobile FEAT-074 UX; desktop list/thread primary)
- [x] Desktop notifications follow wake/local-content rules
- [x] Node URL settings work (FEAT-077)
- [x] Smoke script/checklist recorded; FEAT/TASK-076 Done; CHANGELOG
- [x] Emergency web elevation still Out

## Scope

**In**

- Tauri UI surfaces for Wave A behaviors
- Shared Rust client logic reuse

**Out**

- Full browser chat (Wave B); stories/calls/bots

## Files and Crates

- `desktop/` (`src/wave_a.rs`, `index.html`, smoke)
- Shared crates as used by mobile FFI
- Scripts for desktop smoke

## Implementation Notes

1. Land after or in parallel with mobile 070–075; share protocol code.
2. Block Done on FEAT-069 if build is still broken — document residual (accepted: Rust shell Done, WebView soft gap).
3. No JS crypto for identity/messages.

## Test Plan

- CI/build smoke where possible: `cargo test -p sovereign-desktop`, `sovereign-desktop-smoke`
- Manual checklist mirroring mobile Wave A on WebKit hosts

## Documentation Updates

- Promote FEAT/TASK-076; CHANGELOG; desktop README pointers

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
