# FEAT-066: Camera lighting QA

**ID:** FEAT-066  
**Status:** Done (promoted to `_config/features/FEAT-066-camera-lighting-qa.md`)  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-045 wired `mobile_scanner` and waived real-device bright/dim/glare lighting checks to [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3). Beta operators need proof that safety-number QR decode works under realistic lighting so Mobile Beta verification is trustworthy without relying on simulate-scan alone.

## Behavior

Happy path: on a physical Android and/or iOS device, run verification scan for bright indoor, dim, and glare/outdoor cases; record anonymized outcomes; under good lighting, successful decode in under 3 seconds; update `_config/verification-qa-checklist.md` Camera/lighting rows from waived to evidenced; post summary on #3 and verify-notes.

Edge cases:

- Decode fails in glare/dim → record time and outcome; file follow-up if under-3s target fails in bright indoor.
- Camera permission denied → document; do not claim Done.
- Only one platform available → Done with that platform + explicit other-platform residual comment on #3.

## Architecture

Extends `mobile/lib/verification/` (FEAT-011 / FEAT-045). Camera via existing Flutter `mobile_scanner` plugin; safety numbers from Rust/FFI only—no Dart cryptography.

## Public APIs / UI Surfaces

- Verification screen live scan (plugin path)
- Simulate-scan retained for CI
- Checklist + verify-notes evidence surfaces

## Security and Privacy

- No PII in study notes, screenshots, or issues (no face photos, names, or device serials tied to people).
- Never log private keys, mnemonics, or PINs.
- QR payload remains public verifying key material only.

## Configuration, Limits, and TTLs

Target: successful QR decode in under 3 seconds under good (bright indoor) lighting when camera is wired.

## Testing

- Manual: bright / dim / glare lighting cases on device
- Automated: existing `flutter test` with simulate-scan remains green

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.1; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-066
- Prior: FEAT-045; checklist `_config/verification-qa-checklist.md`
- Tracker: [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
- Changelog: Unreleased item referencing FEAT-066 (after implement)

## How to Operate / Debug

1. Build/install per FEAT-044/051 device path.
2. Open verification; enable camera; run lighting matrix from checklist.
3. Write anonymized results to `stages/03_verify/output/verify-notes-feat-066.md` and comment on #3.
4. Never attach photos that show faces or identifiable environments if avoidable.
