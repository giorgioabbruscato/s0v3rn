# FEAT-066: Camera lighting QA

**ID:** FEAT-066  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-045 wired `mobile_scanner` and waived real-device bright/dim/glare lighting checks to [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3). Beta operators need a reproducible lighting matrix (CI proxy + device-lab runbook) so verification QR decode evidence is trustworthy without relying on simulate-scan alone.

## Behavior

Happy path: CI proxy asserts public verifying-key payload decode under the good-lighting budget (&lt;3s); dim/glare rows documented in the matrix; device lab fills live-camera rows when hardware is attached; checklist and verify-notes updated; no PII.

Edge cases:

- No adb/device/farm → engineering Done via CI proxy + methodology; live-camera residual stays on [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) (soft gap, same pattern as FEAT-054).
- Decode fails in glare/dim on device → record time and outcome; file follow-up if bright-indoor &lt;3s fails.
- Camera permission denied → document; do not claim live-camera Done.

## Architecture

Extends `mobile/lib/verification/` (FEAT-011 / FEAT-045). New `lighting_qa.dart` matrix + CI proxy; `QrCameraScannerPage.lastDecodeLatency` for device-lab timing. Camera via existing Flutter `mobile_scanner`; safety numbers from Rust/FFI only—no Dart cryptography.

## Public APIs / UI Surfaces

- `LightingQaMatrix.runCiProxyBright` / `runCiProxyMatrix` / `toMarkdownReport`
- `QrCameraScannerPage.lastDecodeLatency` (milliseconds only; no frames logged)
- Checklist + `stages/03_verify/output/camera-lighting-qa.md`

## Security and Privacy

- No PII in study notes, screenshots, or issues (no face photos, names, or device serials tied to people).
- Never log private keys, mnemonics, or PINs.
- QR payload remains public verifying key material only.

## Configuration, Limits, and TTLs

Target: successful QR decode in under 3 seconds under good (bright indoor) lighting when camera is wired. CI proxy enforces the same budget on the shared payload decode path.

## Testing

- `flutter test test/lighting_qa_test.dart`
- `./scripts/camera_lighting_qa.sh`
- Manual device matrix when adb/device available (see evidence report)

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.1; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-066
- Prior: FEAT-045; checklist `_config/verification-qa-checklist.md`
- Tracker / live residual: [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
- Evidence: `stages/03_verify/output/camera-lighting-qa.md`, `verify-notes-feat-066.md`
- Changelog: Unreleased item referencing FEAT-066

## How to Operate / Debug

1. `./scripts/camera_lighting_qa.sh` (CI proxy).
2. Device lab: install per FEAT-044/051; open verification live scan; run bright/dim/glare; record `lastDecodeLatency` ms only into the evidence template.
3. Never attach photos that show faces or identifiable environments if avoidable.
