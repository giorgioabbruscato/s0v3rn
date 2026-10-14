# TASK-091: Disable or tightly scope Android backup

**ID:** TASK-091  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** High  
**Audit findings:** M-06  
**MASVS:** MASVS-STORAGE-1  
**Owner area:** android  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Prevent Auto Backup / `adb backup` from extracting app data (including anything not exclusively Keystore-backed) by setting `allowBackup="false"` or equivalent exclusion rules.

## Problem summary

Main `AndroidManifest.xml` omits `android:allowBackup="false"` and has no `dataExtractionRules` / `fullBackupContent`.

## Acceptance Criteria

- [ ] `android:allowBackup="false"` **or** scoped rules excluding sealed blobs and local DB paths
- [ ] Document SQLCipher path exclusions when FEAT-047 lands on mobile
- [ ] `adb backup` yields empty/excluded payload in verification notes
- [ ] Manifest lint / CI check preferred
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** AndroidManifest + backup XML rules  
**Out:** iOS backup domain exclusions (separate if needed); Keystore API changes

## Dependencies

- Related: TASK-097 / FEAT-047 when durable DB exists

## Files and Crates

- `mobile/android/app/src/main/AndroidManifest.xml`
- Optional `res/xml/` backup/extraction rules

## Implementation Notes

Prefer `allowBackup="false"` for messenger L2 unless product requires limited cloud backup of non-sensitive prefs only.

## Test Plan

- Manual: `adb backup` inspection
- CI manifest assertion if available

## Documentation Updates

- FEAT-087; FEAT-047 cross-note; CHANGELOG

## Definition of Done

- [ ] Code / manifest
- [ ] Verification evidence recorded
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
