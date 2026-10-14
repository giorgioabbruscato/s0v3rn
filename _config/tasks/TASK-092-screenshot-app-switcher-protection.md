# TASK-092: Screenshot and app-switcher protection

**ID:** TASK-092  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Android sensitive activities set `FLAG_SECURE` (or equivalent)
- [ ] iOS obscures UI on deactivate / background
- [ ] Flutter privacy overlay considered for unlock/chat/recovery if platform hooks insufficient
- [ ] App switcher shows blank/obscured task; screencap blocked or black on secure windows
- [ ] Phase 5 / FEAT-087 status aligned with evidence
- [ ] CHANGELOG when Done

## Scope

**In:** platform hooks + sensitive Flutter screens  
**Out:** DRM-proof against determined screen cameras; desktop

## Dependencies

- Related: TASK-103 (Phase 5 doc alignment)

## Files and Crates

- `MainActivity.kt`, `AppDelegate.swift`, Flutter unlock/chat/recovery screens
- `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`

## Implementation Notes

Apply to unlock, chat, recovery, invite QR at minimum.

## Test Plan

- Manual app-switcher on iOS/Android
- `adb shell screencap` expectation documented

## Documentation Updates

- Phase 5 evidence; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Device verification notes
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
