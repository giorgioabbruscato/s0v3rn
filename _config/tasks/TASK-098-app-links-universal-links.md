# TASK-098: App Links / Universal Links for invites

**ID:** TASK-098  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
**Priority:** Medium  
**Audit findings:** M-13  
**MASVS:** MASVS-PLATFORM-1  
**Owner area:** android / ios  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Register verified HTTPS App Links / Universal Links for invites; keep custom-scheme as secondary; preserve unlock-then-confirm add-contact UX so a malicious sibling app cannot silently consume invites.

## Problem summary

Dart `InviteId` / `DeepLinkRouter` exist, but manifests lack `intent-filter` / `CFBundleURLTypes` / entitlements. Custom schemes are spoofable by design once registered alone.

## Acceptance Criteria

- [ ] HTTPS App Links (Android) + Universal Links (iOS) registered for invite URLs
- [ ] Custom `sovereign://` secondary only, with same confirm-after-unlock
- [ ] Opening link after unlock shows confirm UI only (no silent add)
- [ ] Document assetlinks / apple-app-site-association hosting requirements
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** platform registration + existing router integration  
**Out:** changing invite ID format; web emergency client deep links

## Dependencies

- Related: FEAT-071 contact invite UX; hosting for association files (ops)

## Files and Crates

- `mobile/lib/invite/invite_id.dart`, `deep_link_router.dart`
- `AndroidManifest.xml`, `Info.plist`, entitlements
- Association files (docs or `docs/` hosting notes)

## Implementation Notes

Do not register custom scheme without the unlock-then-confirm gate already designed.

## Test Plan

- Manual: sibling-app spoof attempt notes; happy-path open → confirm
- Unit tests for router remain green

## Documentation Updates

- FEAT-071 / FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code + platform config
- [ ] Verification notes
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
