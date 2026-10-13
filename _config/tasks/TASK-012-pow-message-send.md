# TASK-012: Wire PoW + rate limit into protocol message send

**ID:** TASK-012  
**Feature:** FEAT-012  
**Sprint:** Sprint 2  
**Status:** Done  

## Goal

Create `sovereign-protocol` and implement a stranger message-send API that applies FEAT-010 rate limiting and FEAT-009 PoW, plus document difficulty calibration (Task 2.6).

## Acceptance Criteria

- [x] Workspace member `crates/sovereign-protocol` depends only on `sovereign-crypto`
- [x] `MessageSender::prepare_stranger_send` returns envelope with verifiable PoW
- [x] Rate-limit decision attached (delay may be non-zero after soft limit)
- [x] `_config/pow-calibration.md` documents calibration process
- [x] Gates green; CHANGELOG cites FEAT-012

## Scope

**In:** protocol crate send path, calibration doc, FEAT/TASK-012  
**Out:** Real network transport, ARM asm opts, physical device battery labs (document methodology only)

## Files and Crates

`crates/sovereign-protocol/**`, `_config/pow-calibration.md`, FEAT/TASK-012, CHANGELOG, workspace Cargo.toml

## Implementation Notes

1. Challenge = SHA-256(payload || peer_id) via crypto PoW challenge bytes.
2. Use low difficulty in unit tests; production uses `calculate_pow_difficulty`.
3. Battery/ARM items: document as future ops notes in calibration doc (no false claims of measured lab data).

## Test Plan

`cargo test -p sovereign-protocol`; workspace coverage script.

## Documentation Updates

Promote FEAT/TASK-012; CHANGELOG; notes; questionnaire.

## Definition of Done

- [x] Code / Tests / Coverage / Docs / rustdoc / CHANGELOG / gate scripts
