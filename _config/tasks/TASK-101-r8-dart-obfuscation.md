# TASK-101: Enable R8 and Dart obfuscation for release

**ID:** TASK-101  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] R8 enabled for release with working keep rules for Flutter/plugins
- [ ] `flutter build` uses obfuscation + split debug info in release pipeline
- [ ] Mapping / debug-info artifacts stored privately (not in public repo)
- [ ] Release `classes.dex` shows obfuscated names; crash symbolication verified
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** Gradle release + CI/build scripts  
**Out:** full anti-RE (optional resilience); iOS bitcode (N/A)

## Dependencies

- Related: TASK-089 release signing pipeline

## Files and Crates

- `mobile/android/app/build.gradle.kts`
- `mobile/README.md` / CI build scripts

## Implementation Notes

Validate plugin reflectives after R8; keep consumer ProGuard rules as needed.

## Test Plan

- Release APK inspection; crash symbolication dry-run

## Documentation Updates

- mobile README; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Build config + pipeline
- [ ] Verification evidence
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
