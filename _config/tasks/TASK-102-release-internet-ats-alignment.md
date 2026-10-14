# TASK-102: Release INTERNET permission + ATS/NSC alignment

**ID:** TASK-102  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] Main manifest gains `INTERNET` when release networking is enabled
- [x] Cleartext remains denied (TASK-093 NSC); no `NSAllowsArbitraryLoads` true
- [x] Release network path uses HTTPS only; ATS/NSC lint clean
- [x] Docs note debug vs release permission split
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Device-lab HTTPS smoke on physical release build | Soft — operator confirms cleartext remote still fails; static checks + NodeConfig unit tests cover policy |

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
- `_config/security/mobile-network-transport.md`
- `scripts/check_release_internet_ats.sh`

## Implementation Notes

1. Main manifest declares `INTERNET` with TASK-102/093 pairing comments; debug/profile overlays remain redundant for tooling clarity.
2. `Info.plist` sets `NSAppTransportSecurity` → `NSAllowsArbitraryLoads` = false (no exception domains).
3. Transport policy doc + CI assert; NodeConfig release HTTPS-only unchanged (TASK-093).

## Test Plan

- [x] `./scripts/check_release_internet_ats.sh`
- [x] `./scripts/check_android_nsc_cleartext.sh`
- [x] `flutter test test/node_config_test.dart`
- [ ] Device-lab HTTPS smoke / cleartext negative (human soft gap)

## Documentation Updates

- FEAT-087; `_config/security/mobile-network-transport.md`; mobile README; CHANGELOG

## Definition of Done

- [x] Manifest / docs
- [x] Verification
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
