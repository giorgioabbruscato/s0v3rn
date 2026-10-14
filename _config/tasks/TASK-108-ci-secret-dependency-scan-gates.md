# TASK-108: CI secret and dependency scan gates

**ID:** TASK-108  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** Medium  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add PR/push CI gates for `cargo audit`, `npm audit` (web/desktop), and gitleaks (or equivalent), and pin GitHub Actions to full commit SHAs — closing SC-MED-008 / OWASP A08 / Secrets P1 scanning gaps.

## Acceptance Criteria

- [ ] Workflow on PR (and/or push to default branch): `cargo audit` fails the job on unsuppressed advisories
- [ ] `npm audit --omit=dev` (or project-equivalent) for `web/` and `desktop/` fails on high/critical (policy documented)
- [ ] gitleaks (or trufflehog/detect-secrets) runs on changed files / full tree; baseline checked in if needed
- [ ] Third-party Actions pinned to full SHAs (not floating tags alone)
- [ ] Document how to refresh allowlists / baselines under `stages/03_verify/` or `_config/`
- [ ] Audit refs: **SC-MED-008**; OWASP A08; Secrets P1 scanning
- [ ] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-108

## Scope

**In**

- `.github/workflows/*` (respect private-repo Actions constraints; document manual/local verify if Actions disabled)
- Optional pre-commit hook config
- Baseline file for known lab fixtures if scanner false-positives

**Out**

- Rewriting git history
- Enabling GitHub Secret Scanning on private repos (note as operator follow-up when public)

## Files and Crates

`.github/workflows/`, optional `.pre-commit-config.yaml`, verify script under `scripts/` or `stages/03_verify/`

## Implementation Notes

1. Source: `security-audit-2026-10-14/00-executive-summary.md` P1 #8; `03-secrets-audit.md`.
2. If GitHub Actions remain disabled for the private repo, ship a `scripts/` entrypoint and document required local/CI-equivalent run for verify stage.
3. Coordinate advisory fail policy with TASK-107 (sharks/rustls).

## Test Plan

- CI (or script) dry-run on current tree; intentional dummy secret in a throwaway branch fails gitleaks then is discarded
- Documented suppressions only for Accepted Risk fixtures

## Documentation Updates

- FEAT-079; `_config/deployment.md` or contribute guide; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
