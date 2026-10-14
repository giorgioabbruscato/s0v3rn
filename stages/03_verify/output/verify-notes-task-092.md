# Verify notes — TASK-092 screenshot / app-switcher protection

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_screenshot_protection.sh
cd mobile && flutter test test/screen_privacy_guard_test.dart
```

Also hooked from `.github/workflows/android-release-signing.yml` (gate-self-test).

## Android (device / emulator)

1. Install release or lab APK.
2. Open unlock or chat; leave app via Recents — thumbnail should be blank/secure.
3. `adb shell screencap -p /sdcard/sov_cap.png` then `adb pull` — expect black /
   failed capture on FLAG_SECURE windows (OEM-dependent; Secure flag is the
   contract).

## iOS (soft gap on CLT-only hosts)

Full **Xcode** required for Simulator/device app-switcher check:

1. CI: `mobile-device-builds.yml` / `mobile-ffi.yml` macos runners build the app.
2. On Xcode host: background the app; app switcher should show blank system
   background cover (`ios-privacy-cover`), not PIN/chat/QR content.

Host with Command Line Tools only cannot run this lab step — code paths are in
`AppDelegate.swift` + `SceneDelegate.swift`.

## Residual

Not DRM against physical cameras or rooted screencap bypasses.
