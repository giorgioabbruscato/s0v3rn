# TASK-107: Mitigate `sharks` and bump `rustls`

**ID:** TASK-107  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** High  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Clear OWASP A06 dependency findings: replace or mitigate `sharks` 0.5.0 (RUSTSEC-2024-0398 Shamir bias) on the recovery path, and bump `rustls` to ≥ 0.23.46 (and transitive advisory clean-up as required).

## Acceptance Criteria

- [ ] Recovery Shamir path no longer depends on vulnerable `sharks` 0.5.0 behavior — replace crate, fork with fix, or documented compensating control with tests proving unbiased coefficients / safe API use
- [ ] `cargo audit` no longer lists **RUSTSEC-2024-0398** for workspace recovery crates
- [ ] `rustls` (direct or via reqwest/tonic) ≥ 0.23.46; related RUSTSEC-2026-0346–0349 addressed or accepted with rationale in TASK notes
- [ ] Existing Shamir recovery tests (FEAT-005 / TASK-005 lineage) pass after change
- [ ] Audit refs: **SC-HIGH-006**; OWASP A06
- [ ] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-107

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

1. Source: `security-audit-2026-10-14/01-owasp-audit.md` SC-HIGH-006 / rustls notes.
2. Prefer maintained Shamir implementation with constant-time / unbiased coefficients per advisory guidance.
3. Coordinate with FEAT-005 docs if public API of share split/combine changes.

## Test Plan

- Unit: split/combine round-trip; threshold reconstruction
- `cargo audit` clean for RUSTSEC-2024-0398
- Regression: existing crypto recovery tests green

## Documentation Updates

- FEAT-005 / FEAT-079; `_config/crypto-security.md` if present; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
