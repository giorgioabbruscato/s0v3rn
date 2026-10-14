# TASK-093: NSC cleartext deny + HTTPS-only NodeConfig in release

**ID:** TASK-093  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] Ship NSC with `cleartextTrafficPermitted="false"`; localhost allowlist only for debug flavors
- [ ] Release build rejects all `http://` node URLs (tests updated)
- [ ] Debug flavor: localhost cleartext still works for lab
- [ ] Release cannot open `http://evil.example`
- [ ] CHANGELOG / FEAT-087 when Done

## Scope

**In:** Android NSC + `node_config.dart` / settings release policy  
**Out:** Certificate pinning (TASK-090); adding INTERNET permission itself (TASK-102)

## Dependencies

- Related: FEAT-077 node config; TASK-090 pinning; TASK-102 release INTERNET

## Files and Crates

- `mobile/android/app/src/main/res/xml/network_security_config.xml` (new)
- `AndroidManifest.xml` NSC reference
- `mobile/lib/settings/node_config.dart`, `node_settings_screen.dart`

## Implementation Notes

1. Update tests that currently expect evil.example HTTP under ack for release path.
2. Keep self-host lab workflow on debug/localhost.

## Test Plan

- Unit: release parser rejects HTTP; debug localhost OK
- Emulator: cleartext to remote host fails at platform or app layer

## Documentation Updates

- FEAT-077 residual; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Code
- [ ] Tests (Red-Green-Refactor complete)
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
