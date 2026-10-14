# TASK-108: CI secret and dependency scan gates

**ID:** TASK-108  
**Feature:** FEAT-079  
**Sprint:** security-audit-2026-10-14 P1  
**Priority:** Medium  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add PR/push CI gates for `cargo audit`, `npm audit` (web/desktop), and gitleaks (or equivalent), and pin GitHub Actions to full commit SHAs — closing SC-MED-008 / OWASP A08 / Secrets P1 scanning gaps.

## Acceptance Criteria

- [x] Workflow on PR (and/or push to default branch): `cargo audit` fails the job on unsuppressed advisories
- [x] `npm audit --omit=dev` (or project-equivalent) for `web/` and `desktop/` fails on high/critical (policy documented)
- [x] gitleaks (or trufflehog/detect-secrets) runs on changed files / full tree; baseline checked in if needed
- [x] Third-party Actions pinned to full SHAs (not floating tags alone)
- [x] Document how to refresh allowlists / baselines under `stages/03_verify/` or `_config/`
- [x] Audit refs: **SC-MED-008**; OWASP A08; Secrets P1 scanning
- [x] FEAT/TASK docs + CHANGELOG cite FEAT-079 / TASK-108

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
2. Shipped `scripts/security_scans.sh` as the verify-stage entrypoint when Actions are disabled for the private repo; workflow YAML still declares PR/push triggers for when Actions are enabled.
3. `.gitleaks.toml` extends default rules; allowlists only documented lab SQLCipher samples + known false positives (`sov_emergency_ack_v1`, prose `TLS/federation`).
4. Pinned Actions in `security-scans.yml` and `mobile-device-builds.yml` to full commit SHAs.
5. Policy / allowlist refresh: `_config/security-scans.md`. Residual `cargo audit` warnings (unmaintained/unsound) do not fail the gate.

## Test Plan

- [x] `./scripts/security_scans.sh` dry-run on current tree — all gates passed
- [x] Intentional RSA private key fixture fails gitleaks; discarded after check
- [x] Documented suppressions only for Accepted Risk fixtures

## Documentation Updates

- FEAT-079; `_config/security-scans.md`; `_config/deployment.md`; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete) — gate script + gitleaks allowlist verification
- [x] Coverage meets harness thresholds (N/A for CI YAML; no crypto surface change)
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes (N/A)
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
