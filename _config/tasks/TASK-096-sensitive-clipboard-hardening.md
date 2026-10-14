# TASK-096: Sensitive clipboard flags and expiration

**ID:** TASK-096  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Medium  
**Audit findings:** M-11  
**MASVS:** MASVS-STORAGE-2  
**Owner area:** mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Mark invite / public-id clipboard copies as sensitive, expire pasteboard where OS supports it, and never copy recovery material via the same helpers.

## Problem summary

Invite and device screens use `Clipboard.setData` without Android `EXTRA_IS_SENSITIVE`, iOS pasteboard expiration, or auto-clear.

## Acceptance Criteria

- [x] Android 13+ sensitive clipboard marking for Sov_ IDs / invite links
- [x] iOS pasteboard expiration (or equivalent clear) for those copies
- [x] User warning where UX requires; recovery material never copied by these paths
- [x] Verification notes for overlay/expiry behavior
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Android 13+ clipboard overlay visual | Device lab human |
| iOS pasteboard TTL visual | Device lab / Xcode host |

## Scope

**In:** `invite_share_screen.dart`, `devices_screen.dart`, shared clipboard helper  
**Out:** OS-wide clipboard managers outside app control

## Dependencies

- None

## Files and Crates

- `mobile/lib/security/sensitive_clipboard.dart`
- `SensitiveClipboardPlugin` (Android / iOS)
- `mobile/lib/invite/invite_share_screen.dart`
- `mobile/lib/devices/devices_screen.dart`

## Implementation Notes

Shared `SensitiveClipboard` + MethodChannel `sovereign.clipboard`. Kinds allowlist: `publicId` / `inviteLink` / `deviceOffer` only (no recovery). Default TTL 60s + Dart auto-clear.

## Test Plan

- [x] Unit tests with fake host
- [x] Static check script
- [ ] Device lab overlay / expiry (human)

## Documentation Updates

- FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Verification evidence
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
