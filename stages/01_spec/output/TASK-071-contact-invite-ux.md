# TASK-071: Contact invite UX (Sov_ ID / QR / deep link)

**ID:** TASK-071  
**Feature:** FEAT-071  
**Sprint:** Post-M6 Wave A  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Ship share/add-contact UX via `Sov_` ID, QR, and deep link so users can start chats without phone books.

## Acceptance Criteria

- [ ] Share screen shows ID + QR; copy works
- [ ] Add contact via paste and scan; opens/creates 1:1 thread
- [ ] Invalid ID and lookup failure show safe errors
- [ ] Deep link cold-start routes through unlock then confirm
- [ ] Tests for parse/QR fixtures; no PII in artifacts
- [ ] FEAT/TASK-071 Done; CHANGELOG cites FEAT-071

## Scope

**In**

- Invite/share and add-contact Flutter screens
- Documented deep link scheme
- Federation lookup use where applicable

**Out**

- Global username directory; phone sync; safety-number verify redesign (FEAT-011 stays)

## Files and Crates

- `mobile/lib/invite/` or `mobile/lib/chat/`
- `mobile/test/`
- FEAT-043 lookup client as needed

## Implementation Notes

1. Distinguish invite QR from verification safety QR in copy/UX.
2. Warn that IDs are persistent identifiers.
3. Depend on FEAT-070 conversation row creation.

## Test Plan

- Widget: valid/invalid parse; QR round-trip fixtures
- Manual: two-device QR and paste

## Documentation Updates

- Promote FEAT/TASK-071; deep link scheme in docs or FEAT; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
