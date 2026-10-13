# FEAT-011: Flutter identity verification UI

**ID:** FEAT-011  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Users must compare safety numbers in person. Without a clear Flutter UI for emoji + checksum, QR exchange, and verification status, Sprint 2 Task 2.1 crypto cannot be used on device.

## Behavior

Happy path: the verification screen shows six large emoji and a four-digit checksum for a pairwise safety number (data supplied from Rust/FFI or a demo bridge). Users can show a QR encoding of the local public verifying key, scan a peer QR, and see status 🟢 verified / 🟡 pending / 🔴 mismatch. A video-call integration mockup navigates to a placeholder “encrypted video verify” screen (no real WebRTC in this feature).

Edge cases:

- Missing/incomplete safety data → pending (🟡) with a safe error banner (no secrets).
- Mismatch between local and scanned peer material → 🔴.
- QR scan failure → stay pending; do not crash.
- No Dart cryptography; safety numbers and key bytes come from a `VerificationBridge` abstraction (stub for tests, FFI later).

## Architecture

Flutter app under `mobile/` (`sovereignchat` package). Widgets in `mobile/lib/verification/`. Bridge interface in Dart only; Rust FFI binding is out of scope for this FEAT (uses injectable fake for unit tests). Matches `_config/ffi-flutter-identity.md` (no `pointycastle`).

## Public APIs / UI Surfaces

- `VerificationScreen` — emoji row, checksum, status chip, QR show/scan actions, video mockup button
- `SafetyNumberView` — displays 6 emoji + digits
- `VerificationStatus` enum — verified / pending / mismatch
- `VerificationBridge` — `SafetyNumberData generateSafetyNumber(Uint8List localVk, Uint8List peerVk)` (pure data for UI tests; production later calls Rust)

## Security and Privacy

- Never log mnemonic/PIN/private keys.
- QR payload is public verifying key bytes (or public ID)—not private material.
- No PII on the verification screen.

## Configuration, Limits, and TTLs

None.

## Testing

- Widget/unit tests for emoji visibility, status transitions, QR payload round-trip helpers.
- `flutter test` green; coverage ≥80% when `lcov` available.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Phase / sprint: `_config/phases/01_PHASE_1_IDENTITY_TRUST.md` §1.3, `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.2
- Tasks: TASK-011
- Changelog: FEAT-011

## How to Operate / Debug

1. `cd mobile && flutter test`
2. Run app: `flutter run` (simulator)
3. Confirm architecture: `python3 scripts/validate_architecture.py`
