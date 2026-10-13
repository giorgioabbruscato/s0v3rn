# TASK-057: Sprint 9 Task 9.1 — Tauri desktop app

**ID:** TASK-057  
**Feature:** FEAT-057  
**Sprint:** Sprint 9  
**Status:** Done  

## Goal

Scaffold/ship `desktop/` Tauri + Rust with OS keychain identity and local-node chat smoke.

## Acceptance Criteria

- [x] Scaffold/ship `desktop/` Tauri + Rust app (local-first)
- [x] OS keychain for sealed identity material (`OsKeyringStore` path)
- [x] Security UX consistent with mobile threat model
- [x] Smoke: identity + 1:1 chat against test node (`desktop_smoke.sh`)
- [x] FEAT/TASK-057 Done; CHANGELOG cites FEAT-057
- [x] Soft gap #12 documented for full WebView build

## Scope

**In:** desktop scaffold, keychain wiring, smoke, security UX  
**Out:** store upload; full Phase 5 group/file UX

## Files and Crates

`desktop/`, `scripts/desktop_smoke.sh`

## Implementation Notes

CI uses Rust smoke; Tauri WebView is host soft gap #12.

## Test Plan

- `./scripts/desktop_smoke.sh`
- Gates pass

## Documentation Updates

- Roadmap Task 9.1 boxes
- CHANGELOG; questionnaire → 058

## Definition of Done

- [x] Code + tests
- [x] Docs; gates pass
- [x] CHANGELOG cites FEAT-057
