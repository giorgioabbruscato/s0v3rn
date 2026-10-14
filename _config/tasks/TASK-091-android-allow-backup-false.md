# TASK-091: Disable or tightly scope Android backup

**ID:** TASK-091  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] `android:allowBackup="false"` **and** scoped rules excluding sealed blobs and local DB paths
- [x] Document SQLCipher path exclusions when FEAT-047 lands on mobile (FEAT-047 + XML comments)
- [x] `adb backup` yields empty/excluded payload in verification notes — procedure + CI; device lab residual
- [x] Manifest lint / CI check (`scripts/check_android_allow_backup.sh` + release-signing workflow)
- [x] CHANGELOG / FEAT-087 when Done

## Scope

**In:** AndroidManifest + backup XML rules  
**Out:** iOS backup domain exclusions (separate if needed); Keystore API changes

## Dependencies

- Related: TASK-097 / FEAT-047 when durable DB exists

## Files and Crates

- `mobile/android/app/src/main/AndroidManifest.xml`
- `mobile/android/app/src/main/res/xml/backup_rules.xml`
- `mobile/android/app/src/main/res/xml/data_extraction_rules.xml`
- `scripts/check_android_allow_backup.sh`
- `stages/03_verify/output/verify-notes-task-091.md`

## Implementation Notes

1. Prefer `allowBackup="false"` for messenger L2 (landed).
2. Defense-in-depth: exclude-all `fullBackupContent` + `dataExtractionRules` (cloud + device-transfer).
3. `tools:replace` so plugin manifests cannot re-enable backup.

## Test Plan

- [x] `./scripts/check_android_allow_backup.sh`
- [ ] Manual: `adb backup` on device (see verify notes)

## Documentation Updates

- FEAT-087; FEAT-047 cross-note; mobile README; CHANGELOG

## Definition of Done

- [x] Code / manifest
- [x] Verification evidence recorded (CI + verify notes; device adb residual)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
