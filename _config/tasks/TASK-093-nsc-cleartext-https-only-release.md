# TASK-093: NSC cleartext deny + HTTPS-only NodeConfig in release

**ID:** TASK-093  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Medium  
**Audit findings:** M-08, M-18  
**MASVS:** MASVS-NETWORK-1  
**Owner area:** android / mobile  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Deny cleartext at the Android platform layer and refuse non-local `http://` node URLs in release flavors even when the user checks the insecure-HTTP acknowledgment (lab checkbox remains debug/localhost-only).

## Problem summary

No `network_security_config.xml`; Dart `NodeConfig` can accept `http://evil.example` with `acknowledgeInsecureHttp: true`. Platform may still permit cleartext when INTERNET is added for release.

## Acceptance Criteria

- [x] Ship NSC with `cleartextTrafficPermitted="false"`; localhost allowlist only for debug flavors
- [x] Release build rejects all `http://` node URLs (tests updated)
- [x] Debug flavor: localhost cleartext still works for lab
- [x] Release cannot open `http://evil.example`
- [x] CHANGELOG / FEAT-087 when Done

## Scope

**In:** Android NSC + `node_config.dart` / settings release policy  
**Out:** Certificate pinning (TASK-090); adding INTERNET permission itself (TASK-102)

## Dependencies

- Related: FEAT-077 node config; TASK-090 pinning; TASK-102 release INTERNET

## Files and Crates

- `mobile/android/app/src/main/res/xml/network_security_config.xml`
- `mobile/android/app/src/debug/res/xml/network_security_config.xml` (localhost allowlist)
- `AndroidManifest.xml` NSC reference
- `mobile/lib/settings/node_config.dart`, `node_settings_screen.dart`
- `scripts/check_android_nsc_cleartext.sh`

## Implementation Notes

1. Release (`isRelease` / `kReleaseMode`): reject every `http://` URL.
2. Debug Dart: only `127.0.0.1` / `localhost` / `::1` / `10.0.2.2`; ack does not unlock remotes.
3. Profile NSC matches main (no cleartext).

## Test Plan

- [x] Unit: release parser rejects HTTP; debug localhost OK; evil+ack rejected
- [x] `./scripts/check_android_nsc_cleartext.sh`
- [ ] Emulator: cleartext to remote host fails (device lab residual)

## Documentation Updates

- FEAT-077 residual; FEAT-087; CHANGELOG

## Definition of Done

- [x] Code
- [x] Tests (Red-Green-Refactor complete)
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
