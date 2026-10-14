# TASK-089: Production release signing (no debug keystore)

**ID:** TASK-089  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] Release `signingConfig` uses upload/release key when configured (CI secrets / local `keystore.properties` — never commit private keys)
- [x] CI fails if release signing cert matches debug (`scripts/check_android_release_signing.sh` + `android-release-signing.yml`)
- [ ] `apksigner verify` shows non-debug cert on **production** release artifacts — **waived human** until upload key exists ([#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13))
- [x] README/store packaging docs updated (no debug-signed production claim; lab opt-in explicit)
- [x] CHANGELOG / FEAT-087 when Done

## Human remainder (waived for agent Done)

| Item | Waiver / issue |
|------|----------------|
| Generate + enroll Play upload keystore | [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13) |
| Populate GitHub Actions `ANDROID_UPLOAD_*` secrets | [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13) |
| Store / Play Console publish | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) |

Agents must **never** commit keystores/passwords or publish to stores.

## Scope

**In:** Gradle signing fail-closed + CI gate + docs  
**Out:** iOS notarization/certs; Play Console account setup (human #13/#9)

## Dependencies

- Related: FEAT-061 store packaging; TASK-101 obfuscation may share release pipeline

## Files and Crates

- `mobile/android/app/build.gradle.kts`
- `mobile/android/keystore.properties.example`
- `scripts/check_android_release_signing.sh`
- `.github/workflows/android-release-signing.yml`
- `mobile/README.md`; `_config/store/packaging-runbook.md`

## Implementation Notes

1. Prefer Play App Signing; store upload key outside repo (#13).
2. Debug signing for `release` only with explicit `-PallowDebugReleaseSigning=true` (lab CI).
3. Without keystore and without opt-in, Gradle **throws** (fail closed).

## Test Plan

- [x] `./scripts/check_android_release_signing.sh --self-test`
- [x] Workflow self-test job documents scaffolding
- [ ] Manual: `apksigner verify --print-certs` on upload-signed APK (human #13)

## Documentation Updates

- FEAT-061 / FEAT-087 cross-link; mobile README; packaging runbook; CHANGELOG

## Definition of Done

- [x] Code / build config (agent scaffolding)
- [x] CI gate (self-test + secret-gated signed build)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
- [x] Human residual checklist linked (#13 / #9)
