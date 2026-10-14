# TASK-102: Release INTERNET permission + ATS/NSC alignment

**ID:** TASK-102  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** Low  
**Audit findings:** M-17  
**MASVS:** MASVS-NETWORK-1, MASVS-CODE-1  
**Owner area:** android / ios  

Status values: Proposed | In progress | Done | Cancelled

## Goal

When networking ships in release messenger builds, add `INTERNET` to the main Android manifest while keeping cleartext denied (NSC) and documenting iOS ATS defaults (no arbitrary loads).

## Problem summary

ATS defaults are good (`NSAllowsArbitraryLoads` absent). `INTERNET` exists only under debug/profile overlays—fine for offline beta, but release networking needs main-manifest INTERNET paired with M-08/M-18 controls.

## Acceptance Criteria

- [ ] Main manifest gains `INTERNET` when release networking is enabled
- [ ] Cleartext remains denied (TASK-093 NSC); no `NSAllowsArbitraryLoads`
- [ ] Release network path uses HTTPS only; ATS/NSC lint clean
- [ ] Docs note debug vs release permission split
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** Android permission placement + ATS documentation  
**Out:** pinning (TASK-090); server TLS config

## Dependencies

- **Depends on:** TASK-093 (cleartext deny) before enabling release INTERNET
- Related: FEAT-077

## Files and Crates

- `mobile/android/app/src/main/AndroidManifest.xml`
- `src/debug|profile/AndroidManifest.xml`
- iOS `Info.plist`

## Implementation Notes

Do not add release INTERNET without NSC + HTTPS-only NodeConfig.

## Test Plan

- Release build network smoke over HTTPS
- Confirm cleartext remote still fails

## Documentation Updates

- FEAT-087; deployment/ATS note; CHANGELOG

## Definition of Done

- [ ] Manifest / docs
- [ ] Verification
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
