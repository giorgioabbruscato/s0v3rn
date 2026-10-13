# TASK-057: Sprint 9 Task 9.1 — Tauri desktop app

**ID:** TASK-057  
**Feature:** FEAT-057  
**Sprint:** Sprint 9  
**Status:** In progress  

## Goal

Scaffold/ship `desktop/` Tauri + Rust with OS keychain identity and local-node chat smoke.

## Acceptance Criteria

- [ ] Scaffold/ship `desktop/` Tauri + Rust app (local-first)
- [ ] OS keychain for sealed identity material
- [ ] Security UX consistent with mobile threat model
- [ ] Smoke: identity + 1:1 chat against test node
- [ ] FEAT/TASK-057 Done; CHANGELOG cites FEAT-057

## Scope

**In:** desktop scaffold, keychain wiring, smoke  
**Out:** store upload; full Phase 5 group/file UX

## Files and Crates

`desktop/`, `sovereign-crypto`, `sovereign-storage`

## Implementation Notes

Prefer workspace member `sovereign-desktop` (src-tauri). Soft-gap full `tauri build` if WebKit/CI missing — document host path.

## Test Plan

- Unit tests for store/smoke helpers
- Manual tauri dev when available

## Documentation Updates

- Roadmap Task 9.1
- CHANGELOG on Done

## Definition of Done

- [ ] Code + tests
- [ ] Docs; gates pass
- [ ] CHANGELOG cites FEAT-057
