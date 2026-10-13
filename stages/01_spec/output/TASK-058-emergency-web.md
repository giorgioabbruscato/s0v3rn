# TASK-058: Sprint 9 Task 9.2 — React + WASM emergency web

**ID:** TASK-058  
**Feature:** FEAT-058  
**Sprint:** Sprint 9  
**Status:** Done  

## Goal

Ship `web/` emergency client with mandatory security warnings, WASM crypto, threat model deltas, and local-node smoke.

## Acceptance Criteria

- [x] Ship `web/` React + WASM emergency client
- [x] Mandatory security warnings before use
- [x] Document threat model deltas vs native clients
- [x] Smoke path against test node; no PII in client logs
- [x] FEAT/TASK-058 Done; CHANGELOG cites FEAT-058

## Scope

**In:** web UI, wasm crate, warnings, threat doc, smoke  
**Out:** store packaging; primary-client parity

## Files and Crates

`web/`, `crates/sovereign-wasm`, `scripts/build_wasm.sh`, `scripts/web_smoke.sh`

## Implementation Notes

wasm-bindgen 0.2.129; getrandom `js` feature for wasm32.

## Test Plan

- vitest gate; cargo wasm tests; web_smoke.sh

## Documentation Updates

- Roadmap Task 9.2 boxes
- CHANGELOG; questionnaire → 9.3 / FEAT-059

## Definition of Done

- [x] Code + tests
- [x] Docs; gates pass
- [x] CHANGELOG cites FEAT-058
