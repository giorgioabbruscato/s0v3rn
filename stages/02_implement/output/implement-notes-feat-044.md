# Implement notes — FEAT-044 / TASK-044

Date: 2026-10-14

## Delivered

- Host script: `scripts/mobile_device_builds.sh` (android / ios / both; `--strict` optional)
- CI workflow: `.github/workflows/mobile-device-builds.yml` (ubuntu APK + macos iOS `--no-codesign`)
- Host Android evidence: `flutter build apk --release` → `mobile/build/app/outputs/flutter-apk/app-release.apk` (46MB; not committed)
- Toolchain pins recorded in verify-notes and `mobile/README.md`

## Host toolchain used (Android)

| Component | Version / path |
|-----------|----------------|
| Flutter | 3.47.7 stable (`$HOME/flutter`) |
| Dart | 3.13.5 |
| JDK | OpenJDK 17.0.20.1 (`brew` `openjdk@17`) |
| Android SDK | `/opt/homebrew/share/android-commandlinetools` (platforms 35/36, build-tools 28.0.3/35/36, NDK 28.2.13676358) |

## Soft gaps

- Host iOS: full Xcode not installed (CLT only) → iOS proven via CI `macos-latest` job, not local host
- Store signing / Play/App Store upload: out of scope (Roadmap Task 10.1)

## Commands

```bash
export PATH="$HOME/flutter/bin:$PATH"
export JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
export ANDROID_SDK_ROOT="$ANDROID_HOME"
./scripts/mobile_device_builds.sh android
# iOS on host with full Xcode:
./scripts/mobile_device_builds.sh ios
```
