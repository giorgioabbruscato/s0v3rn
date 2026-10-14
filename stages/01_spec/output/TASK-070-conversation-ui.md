# TASK-070: Conversation UI (list, thread, composer)

**ID:** TASK-070  
**Feature:** FEAT-070  
**Sprint:** Post-M6 Wave A  
**Status:** Proposed  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace Flutter chat smoke with a usable conversation list, thread history, and composer for 1:1 and groups, decrypting via existing FFI/crypto paths.

## Acceptance Criteria

- [ ] Conversation list shows 1:1 and group threads after unlock
- [ ] Thread renders decrypted history; composer sends sealed text
- [ ] Offline/missing-session errors are typed and safe (no plaintext/key logs)
- [ ] `HomeShell` Chat smoke replaced or clearly subsumed
- [ ] `flutter test` covers list/thread/composer with fixtures
- [ ] FEAT/TASK-070 Done; CHANGELOG cites FEAT-070
- [ ] `validate_architecture.py` and `check_documentation.py` pass

## Scope

**In**

- Flutter conversation UI wired to existing message/session APIs
- Local conversation index suitable for Wave A

**Out**

- Read receipts / typing; replies/reactions; push (FEAT-072); media picker (FEAT-074); desktop (FEAT-076)

## Files and Crates

- `mobile/lib/chat/`
- `mobile/lib/home_shell.dart`
- `mobile/test/`
- FFI / `sovereign-crypto` as already exposed

## Implementation Notes

1. TDD: widget tests with fixture ciphertext first.
2. Reuse FEAT-024/030 open/seal; no Dart crypto.
3. Empty state CTA may link toward FEAT-071 invite.

## Test Plan

- Unit/widget: list empty/populated; thread decrypt fail; send success
- Integration: two identities via local node (manual or script)

## Documentation Updates

- Promote FEAT/TASK-070; CHANGELOG Unreleased; verify-notes when done

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Coverage meets harness thresholds
- [ ] Feature/task docs complete (`_config/conventions.md`)
- [ ] Public APIs have `///` with examples, errors, security notes
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
