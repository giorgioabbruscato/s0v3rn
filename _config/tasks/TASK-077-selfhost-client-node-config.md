# TASK-077: Self-host client node configuration

**ID:** TASK-077  
**Feature:** FEAT-077  
**Sprint:** Post-M6 Wave A  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add in-app node URL settings with health check and docs link so operators and users can point mobile/desktop clients at a self-hosted node without an org admin console.

## Acceptance Criteria

- [x] Settings UI saves validated node base URL
- [x] Health check success/fail surfaced; insecure HTTP requires explicit ack
- [x] Chat traffic uses configured URL after save
- [x] In-app link to self-host quickstart / FEAT-065 docs
- [x] No SSO, directory, or admin plaintext features added
- [x] Tests for URL validation/health mock; FEAT/TASK-077 Done; CHANGELOG

## Scope

**In**

- Mobile + desktop settings (desktop may ship with FEAT-076)
- Health probe against FEAT-036 endpoint
- Docs deep link

**Out**

- Enterprise SSO; admin message access; hosted multi-tenant billing

## Files and Crates

- `mobile/lib/` settings
- `desktop/` settings
- `docs/self-host-quickstart.md` / FEAT-065

## Implementation Notes

1. Confirm switching nodes warns about session implications.
2. Keep env override for CI.

## Test Plan

- Unit: validation; health fail/success
- Manual: Docker node + client chat

## Documentation Updates

- Promote FEAT/TASK-077; CHANGELOG; quickstart cross-link

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
