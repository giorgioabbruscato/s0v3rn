# TASK-069: Sprint 11 Task 11.4 — Tauri WebView / `tauri build`

**ID:** TASK-069  
**Feature:** FEAT-069  
**Sprint:** Sprint 11  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close soft gap [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) with a reproducible Tauri WebView / `tauri build` path while keeping headless Rust smoke green for CI.

## Acceptance Criteria

- [x] Host runs documented `tauri build --debug` / GUI path (`./scripts/tauri_build.sh`; macOS evidence)
- [x] Identity + 1:1 chat via WebView IPC (`wave_a::Shell` Double Ratchet) + optional local-node round-trip command
- [x] `cargo test -p sovereign-desktop` and `./scripts/desktop_smoke.sh` remain green without WebKit
- [x] `desktop/README.md` updated with recorded commands and artifacts
- [x] [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) updated (close or residual comment)
- [x] FEAT/TASK-069 Status Done; CHANGELOG cites FEAT-069

## Scope

**In**

- Wire `src-tauri` main / Tauri commands for GUI smoke
- Host WebKit evidence; headless CI retained
- README + verify-notes evidence

**Out**

- App Store / Play packaging (FEAT-061 / #9)
- Rich chat UX beyond smoke-level ciphertext path
- Soft gaps 066–068 (device lab / human study)

## Files and Crates

- `desktop/ui/index.html`, `desktop/src-tauri/`, `desktop/src/wave_a.rs`
- `scripts/tauri_build.sh`, `scripts/desktop_smoke.sh`
- `stages/03_verify/output/verify-notes-feat-069.md`

## Implementation Notes

1. Promoted FEAT/TASK-069; Status Done.
2. TDD for Shell Double Ratchet + Tauri snapshot helpers.
3. Maintainer-host macOS `tauri build --debug` = Done evidence; CI stays headless.
4. Production `OsKeyringStore` default unchanged; Tauri smoke uses memory store.

## Test Plan

- `./scripts/tauri_build.sh`
- `cargo test -p sovereign-desktop`
- `cargo test -p sovereign-desktop-tauri --lib`
- `./scripts/desktop_smoke.sh`

## Documentation Updates

- `_config/` FEAT/TASK-069; `desktop/README.md`; CHANGELOG; #12; Roadmap Task 11.4

## Definition of Done

- [x] Code (WebView path) + evidence
- [x] Tests (Red-Green-Refactor for new surfaces)
- [x] Feature/task docs in `_config/`
- [x] Public APIs have `///` where added
- [x] `CHANGELOG.md` Unreleased lists FEAT-069
- [x] Architecture + documentation scripts pass (verify stage)
