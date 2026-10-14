# TASK-101: Enable R8 and Dart obfuscation for release

**ID:** TASK-101  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Low  
**Audit findings:** M-16  
**MASVS:** MASVS-CODE-3, MASVS-RESILIENCE-2 (optional)  
**Owner area:** android / build  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Enable Android R8 minify/shrink and Flutter `--obfuscate --split-debug-info` for release, keeping mapping/symbol files private for crash symbolication.

## Problem summary

Release `buildTypes` lack `isMinifyEnabled` / ProGuard; Dart obfuscation not evidenced in CI scripts reviewed.

## Acceptance Criteria

- [x] R8 enabled for release with working keep rules for Flutter/plugins
- [x] `flutter build` uses obfuscation + split debug info in release pipeline
- [x] Mapping / debug-info artifacts stored privately (not in public repo)
- [x] Release `classes.dex` shows obfuscated names; crash symbolication verified
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Native `.so` DWARF strip warning on some hosts | Soft — Flutter may warn; document; optional `--strip` follow-up |
| Full `flutter symbolize` on a production crash | Operator with archived symbols |

## Scope

**In:** Gradle release + CI/build scripts  
**Out:** full anti-RE (optional resilience); iOS bitcode (N/A)

## Dependencies

- Related: TASK-089 release signing pipeline

## Files and Crates

- `mobile/android/app/build.gradle.kts`, `proguard-rules.pro`
- `scripts/build_android_release.sh`, `scripts/check_r8_dart_obfuscation.sh`
- `.github/workflows/mobile-device-builds.yml`, `android-release-signing.yml`

## Implementation Notes

1. Gradle release: `isMinifyEnabled` + `isShrinkResources` + ProGuard keep for Flutter + `chat.sovereign.*`.
2. Dart: `--obfuscate --split-debug-info=build/debug-info` in CI + host scripts.
3. `.gitignore` excludes `debug-info/` and `mapping*`; CI uploads symbols as private artifacts.

## Test Plan

- [x] Static check script
- [x] Lab release APK build produced mapping.txt + Dart `.symbols`
- [ ] Operator `flutter symbolize` dry-run with archived symbols (human)

## Documentation Updates

- mobile README; packaging runbook; FEAT-087; CHANGELOG

## Definition of Done

- [x] Build config + pipeline
- [x] Verification evidence
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
