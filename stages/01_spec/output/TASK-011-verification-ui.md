# TASK-011: Flutter verification UI (emoji, QR, status, video mockup)

**ID:** TASK-011  
**Feature:** FEAT-011  
**Sprint:** Sprint 2  
**Status:** Done  

## Goal

Create a real `mobile/` Flutter app and implement Sprint 2 Task 2.2 verification UI: emoji + checksum display, QR show/scan, status indicators, and a video-call verification mockup—without Dart crypto.

## Acceptance Criteria

- [x] `mobile/pubspec.yaml` exists; app builds/tests with Flutter
- [x] Emoji + 4-digit checksum widgets render from `SafetyNumberData`
- [x] Verification status indicators: verified / pending / mismatch
- [x] QR encode/decode helpers for public verifying-key payload
- [x] Video call integration mockup screen (placeholder, no WebRTC)
- [x] No forbidden Dart crypto packages
- [x] `flutter test` green; architecture + documentation scripts pass; CHANGELOG cites FEAT-011

## Scope

**In:** `mobile/` app scaffold, `lib/verification/**`, widget tests, FEAT/TASK-011 docs  
**Out:** Real FFI to Rust (Task 2.5 can wire a demo bridge), camera lighting lab tests, production WebRTC

## Files and Crates

`mobile/**`, `_config/features/FEAT-011-*.md`, `_config/tasks/TASK-011-*.md`, `CHANGELOG.md`

## Implementation Notes

1. Prefer `flutter create` then add verification package layout.
2. Use `qr_flutter` for QR display; scanning can use a testable decode helper + mock scanner callback (full camera optional if plugins block CI).
3. Safety number strings for UI tests may be precomputed fixtures (as if from Rust).

## Test Plan

`flutter test` with widget tests for status and display; architecture validator on pubspec.

## Documentation Updates

Promote FEAT/TASK-011; CHANGELOG; questionnaire; implement/verify notes.

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Coverage meets harness thresholds (Flutter ≥80% when measurable)
- [x] Feature/task docs complete
- [x] Public APIs documented
- [x] CHANGELOG Unreleased lists FEAT-011 or TASK-011
- [x] Architecture and documentation scripts pass
