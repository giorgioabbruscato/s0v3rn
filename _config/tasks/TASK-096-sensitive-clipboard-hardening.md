# TASK-096: Sensitive clipboard flags and expiration

**ID:** TASK-096  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Android 13+ sensitive clipboard marking for Sov_ IDs / invite links
- [ ] iOS pasteboard expiration (or equivalent clear) for those copies
- [ ] User warning where UX requires; recovery material never copied by these paths
- [ ] Verification notes for overlay/expiry behavior
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** `invite_share_screen.dart`, `devices_screen.dart`, shared clipboard helper  
**Out:** OS-wide clipboard managers outside app control

## Dependencies

- None

## Files and Crates

- `mobile/lib/invite/invite_share_screen.dart`
- `mobile/lib/devices/devices_screen.dart`

## Implementation Notes

Prefer a small shared helper for sensitive set/clear to avoid drift.

## Test Plan

- Platform-specific manual checks; unit tests with fakes if channels allow

## Documentation Updates

- FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Verification evidence
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
