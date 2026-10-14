# Verify notes — TASK-102 release INTERNET + ATS

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_release_internet_ats.sh
./scripts/check_android_nsc_cleartext.sh
cd mobile && flutter test test/node_config_test.dart
plutil -lint mobile/ios/Runner/Info.plist
```

## Evidence (this host)

- Main `AndroidManifest.xml` declares `INTERNET` with TASK-102/093 comments.
- `Info.plist` ATS: `NSAllowsArbitraryLoads` = false; `plutil -lint` OK.
- NSC cleartext deny still green (TASK-093).
- All `node_config_test.dart` cases passed (release HTTPS-only).

## Soft gaps

- Device-lab HTTPS smoke on a physical release build (operator).
- Confirm cleartext remote still fails on-device (static + unit policy covered).
