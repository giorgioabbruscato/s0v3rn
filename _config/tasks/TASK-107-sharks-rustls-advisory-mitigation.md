# TASK-107: Mitigate `sharks` and bump `rustls`

**ID:** TASK-107  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** High  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Clear OWASP A06 dependency findings: replace or mitigate `sharks` 0.5.0 (RUSTSEC-2024-0398 Shamir bias) on the recovery path, and bump `rustls` to ≥ 0.23.46 (and transitive advisory clean-up as required).

## Acceptance Criteria

- [x] Recovery Shamir path no longer depends on vulnerable `sharks` 0.5.0 behavior — replace crate, fork with fix, or documented compensating control with tests proving unbiased coefficients / safe API use
- [x] `cargo audit` no longer lists **RUSTSEC-2024-0398** for workspace recovery crates
- [x] `rustls` (direct or via reqwest/tonic) ≥ 0.23.46; related RUSTSEC-2026-0346–0349 addressed or accepted with rationale in TASK notes
- [x] Existing Shamir recovery tests (FEAT-005 / TASK-005 lineage) pass after change
- [x] Audit refs: **SC-HIGH-006**; OWASP A06
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-107

## Scope

**In**

- `Cargo.toml` / `Cargo.lock`, `crates/sovereign-crypto` Shamir module
- Advisory triage notes for residual rustls Low/Medium if any remain

**Out**

- Full crypto redesign beyond Shamir dependency fix
- npm audit (TASK-108 CI)

## Files and Crates

`crates/sovereign-crypto`, workspace `Cargo.toml` / `Cargo.lock`, recovery tests

## Implementation Notes

1. Replaced workspace dep `sharks = "0.5"` with `blahaj = "0.6"` (RustSec-recommended fixed fork; unbiased `[0,255]` coefficients).
2. Public `Identity::split_shares` / `combine_shares` API unchanged; share byte layout preserved for recovery of prior shares.
3. Bumped locked `rustls` **0.23.45 → 0.23.46**. Post-bump `cargo audit`: **no vulnerabilities**; RUSTSEC-2024-0398 absent. RUSTSEC-2026-0346–0349 **not present** in current advisory DB scan (resolved by bump / not applicable). Residual **warnings only** (unmaintained `instant`, `proc-macro-error`, `rustls-pemfile`; unsound `glib`/`lru` via desktop/Tauri — out of TASK-107 scope; triage with TASK-108).
4. Operator note: rotate secrets that were repeatedly split with vulnerable `sharks` if those shares remain exposed (advisory guidance).

## Test Plan

- Unit: split/combine round-trip; threshold reconstruction; repeated split stability
- `cargo audit` clean for RUSTSEC-2024-0398
- Regression: existing crypto recovery tests green

## Documentation Updates

- FEAT-005 / FEAT-079; `_config/crypto-security.md`; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
