# FEAT-045: Verification manual QA (camera and 5 participants)

**ID:** FEAT-045  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Automated Flutter tests cover simulate-scan and golden vectors, but real camera lighting and five-participant usability for safety-number verification remain unchecked soft gaps. Closing them is required for trustworthy Mobile Beta (M5).

## Behavior

Happy path: wire a camera scanner plugin (or document a clear simulate→plugin path with a working plugin integration); complete Camera/lighting and User testing (5 participants) sections of `_config/verification-qa-checklist.md`; file feedback as GitHub issues; no PII collected in study artifacts.

Edge cases:

- Plugin unavailable on a platform → document waiver with issue link; do not claim checklist complete.
- Participant cannot complete task → record anonymized outcome; do not collect phone numbers/names.
- Glare/dim failure → file issue; note decode time vs under-3s target.

## Architecture

Extends `mobile/lib/verification/` (FEAT-011). Camera via Flutter plugin (e.g. `mobile_scanner`); safety numbers still from Rust/FFI bridge—no Dart cryptography.

## Public APIs / UI Surfaces

- Verification screen scan action uses live camera when plugin is wired
- Simulate-scan retained for CI
- Checklist evidence in verify-notes / issues

## Security and Privacy

- No PII in study notes, screenshots, or issues (anonymize participants).
- Never log private keys, mnemonics, or PINs.
- QR payload remains public verifying key material only.

## Configuration, Limits, and TTLs

None. Target: successful QR decode in under 3 seconds under good lighting when camera is wired.

## Testing

- Manual: bright / dim / glare lighting cases
- Manual: 5-participant usability (emoji readability, match vs mismatch)
- Automated: existing `flutter test` remains green with simulate-scan

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.2; `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.5 soft gap
- Tasks: TASK-045
- Checklist: `_config/verification-qa-checklist.md`
- Related FEAT: FEAT-011
- Changelog: Unreleased item referencing FEAT-045 (on implementation)

## How to Operate / Debug

1. Run app with camera permission; exercise scan in varied light.
2. Keep simulate-scan for CI when hardware is absent.
3. File issues with anonymized repro steps only.
