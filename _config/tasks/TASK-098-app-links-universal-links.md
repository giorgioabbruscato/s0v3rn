# TASK-098: App Links / Universal Links for invites

**ID:** TASK-098  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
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

- [x] HTTPS App Links (Android) + Universal Links (iOS) registered for invite URLs
- [x] Custom `sovereign://` secondary only, with same confirm-after-unlock
- [x] Opening link after unlock shows confirm UI only (no silent add)
- [x] Document assetlinks / apple-app-site-association hosting requirements
- [x] CHANGELOG / FEAT-087 when Done

## Soft gaps

| Gap | Path |
|-----|------|
| Live DNS + `assetlinks.json` / AASA hosting | Ops — `_config/ops/invite-app-links.md` |
| Upload cert SHA-256 / Apple Team ID in templates | Human — Play Console / Apple Developer |

## Scope

**In:** platform registration + existing router integration  
**Out:** changing invite ID format; web emergency client deep links

## Dependencies

- Related: FEAT-071 contact invite UX; hosting for association files (ops)

## Files and Crates

- `mobile/lib/invite/invite_id.dart`, `deep_link_router.dart`, `invite_link_listener.dart`, `pending_invite_host.dart`
- `AndroidManifest.xml`, `Info.plist`, `Runner.entitlements`
- `_config/ops/invite-app-links.md` + association templates

## Implementation Notes

Primary share: `https://invite.sovereign.chat/u/<Sov_ID>`. `app_links` captures URIs. `PendingInviteHost` after unlock.

## Test Plan

- [x] Unit/widget: HTTPS parse; confirm-not-silent-add
- [x] Static check script
- [ ] Device lab + live association host (human)

## Documentation Updates

- FEAT-071 / FEAT-087; CHANGELOG; ops hosting notes

## Definition of Done

- [x] Code + platform config
- [x] Verification notes
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
