# TASK-092: Screenshot and app-switcher protection

**ID:** TASK-092  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Medium  
**Audit findings:** M-07  
**MASVS:** MASVS-STORAGE-2, MASVS-PLATFORM-3  
**Owner area:** android / ios / mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Prevent chat, PIN, mnemonic, and invite QR from appearing in recents screenshots and casual screen capture by enabling Android `FLAG_SECURE` and iOS background privacy obscure.

## Problem summary

Phase 5 marks Screenshot Prevention done, but `MainActivity` / `AppDelegate` and Flutter screens have no `FLAG_SECURE`, privacy screen, or background blur.

## Acceptance Criteria

- [x] Android sensitive activities set `FLAG_SECURE` (MainActivity)
- [x] iOS obscures UI on deactivate / background (AppDelegate + SceneDelegate)
- [x] Flutter privacy overlay (`ScreenPrivacyGuard` wraps app home)
- [x] App switcher shows blank/obscured task; screencap blocked or black on secure windows — hooks + verify notes; device lab residual
- [x] Phase 5 / FEAT-087 status aligned with evidence
- [x] CHANGELOG when Done

## Soft gaps

| Gap | Path |
|-----|------|
| iOS device app-switcher visual verify | Needs full Xcode; CLT-only hosts document CI macos path |
| OEM screencap variance | FLAG_SECURE is the contract; note in verify-notes |

## Scope

**In:** platform hooks + Flutter privacy guard (covers unlock/chat/invite via app root)  
**Out:** DRM-proof against determined screen cameras; desktop

## Dependencies

- Related: TASK-103 (Phase 5 doc alignment)

## Files and Crates

- `MainActivity.kt`, `AppDelegate.swift`, `SceneDelegate.swift`
- `mobile/lib/security/screen_privacy_guard.dart`, `main.dart`
- `scripts/check_screenshot_protection.sh`
- `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`

## Implementation Notes

1. App-wide FLAG_SECURE + Flutter overlay covers unlock, chat, recovery, invite QR.
2. iOS blank `UIView` on resign/background; remove on active.

## Test Plan

- [x] `./scripts/check_screenshot_protection.sh`
- [x] Widget tests for lifecycle overlay
- [ ] Manual app-switcher / `adb screencap` (verify notes)

## Documentation Updates

- Phase 5 evidence; FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Device verification notes (procedure + soft gaps)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
