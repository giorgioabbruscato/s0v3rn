# TASK-077: Self-host client node configuration

**ID:** TASK-077  
**Feature:** FEAT-077  
**Sprint:** Post-M6 Wave A  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Add in-app node URL settings with health check and docs link so operators and users can point mobile/desktop clients at a self-hosted node without an org admin console.

## Acceptance Criteria

- [ ] Settings UI saves validated node base URL
- [ ] Health check success/fail surfaced; insecure HTTP requires explicit ack
- [ ] Chat traffic uses configured URL after save
- [ ] In-app link to self-host quickstart / FEAT-065 docs
- [ ] No SSO, directory, or admin plaintext features added
- [ ] Tests for URL validation/health mock; FEAT/TASK-077 Done; CHANGELOG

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

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
