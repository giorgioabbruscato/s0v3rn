# TASK-089: Production release signing (no debug keystore)

**ID:** TASK-089  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Proposed  
**Priority:** High  
**Audit findings:** M-04  
**MASVS:** MASVS-CODE-2  
**Owner area:** android / build  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Stop signing Android `release` builds with the debug keystore; use Play App Signing / upload key and fail CI if release signing resolves to debug.

## Problem summary

`mobile/android/app/build.gradle.kts` sets `signingConfig = signingConfigs.getByName("debug")` for release with an explicit TODO, enabling spoofed “release” APKs on test devices.

## Acceptance Criteria

- [ ] Release `signingConfig` uses upload/release key (CI secrets / local secure store — never commit private keys)
- [ ] CI fails if release signing cert matches debug
- [ ] `apksigner verify` shows non-debug cert on release artifacts
- [ ] README/store packaging docs updated (no debug-signed production claim)
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** Gradle signing + CI gate + docs  
**Out:** iOS notarization/certs (track under FEAT-061 if needed); Play Console account setup (human)

## Dependencies

- Related: FEAT-061 store packaging; TASK-101 obfuscation may share release pipeline

## Files and Crates

- `mobile/android/app/build.gradle.kts`
- `mobile/README.md`; CI workflows under `.github/` if present

## Implementation Notes

1. Prefer Play App Signing; store upload key outside repo.
2. Keep debug signing for `debug` buildType only.

## Test Plan

- CI job: reject debug-signed release
- Manual: `apksigner verify --print-certs` on release APK

## Documentation Updates

- FEAT-061 / FEAT-087 cross-link; mobile README; CHANGELOG

## Definition of Done

- [ ] Code / build config
- [ ] Tests or CI gate
- [ ] Coverage meets harness thresholds (N/A for Gradle-only if documented)
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
