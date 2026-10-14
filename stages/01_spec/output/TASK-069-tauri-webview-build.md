# TASK-069: Sprint 11 Task 11.4 — Tauri WebView / `tauri build`

**ID:** TASK-069  
**Feature:** FEAT-069  
**Sprint:** Sprint 11  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Close soft gap [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) with a reproducible Tauri WebView / `tauri build` path while keeping headless Rust smoke green for CI.

## Acceptance Criteria

- [ ] Host (or CI with WebKit) runs documented `tauri build` / GUI path
- [ ] Identity + 1:1 chat smoke via WebView or documented equivalent against local node
- [ ] `cargo test -p sovereign-desktop` and `./scripts/desktop_smoke.sh` remain green without WebKit
- [ ] `desktop/README.md` updated with recorded commands and artifacts
- [ ] [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) closed or updated
- [ ] FEAT/TASK-069 Status Done; CHANGELOG cites FEAT-069

## Scope

**In**

- Wire `src-tauri` main / Tauri commands as needed for GUI smoke
- Host or optional CI WebKit job documentation
- README + verify-notes evidence

**Out**

- App Store / Play packaging (FEAT-061 / #9)
- Rich chat UX beyond smoke-level ciphertext path
- Soft gaps 066–068

## Files and Crates

- `desktop/` (`index.html`, `tauri.conf.json`, `src-tauri/`)
- `crates/` or workspace package `sovereign-desktop`
- `scripts/desktop_smoke.sh`
- `stages/03_verify/output/verify-notes-feat-069.md` (new)

## Implementation Notes

1. Promote FEAT/TASK-069 after review.
2. TDD for any new Rust/Tauri command surfaces.
3. Prefer maintainer-host evidence if CI WebKit is unavailable; document clearly.
4. Do not weaken production `OsKeyringStore` default for smoke convenience beyond documented test hooks.

## Test Plan

- Host `tauri build` / GUI smoke
- `cargo test -p sovereign-desktop`
- `./scripts/desktop_smoke.sh`

## Documentation Updates

- Promote FEAT/TASK-069; `desktop/README.md`; CHANGELOG; #12; Roadmap Task 11.4

## Definition of Done

- [ ] Code (WebView path) + evidence
- [ ] Tests (Red-Green-Refactor for new surfaces)
- [ ] Coverage meets harness thresholds where code changed
- [ ] Feature/task docs in `_config/` after promote
- [ ] Public APIs have `///` with examples, errors, security notes where added
- [ ] `CHANGELOG.md` Unreleased lists FEAT-069
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
