# Verify notes — FEAT-044 / TASK-044 (Device platform builds)

**Date:** 2026-10-14  
**Commit (host APK evidence):** `dd4bcf2bd6d9caaf6ab7810d614f2013efa460aa`  
**Toolchain:** Flutter 3.47.7 (stable), Dart 3.13.5, JDK 17 (Homebrew openjdk@17), Android SDK 36.0.0 / NDK 28.2.13676358

## Paths

| Path | Location |
|------|----------|
| Host script | `scripts/mobile_device_builds.sh` |
| CI workflow | `.github/workflows/mobile-device-builds.yml` |
| Host docs | `mobile/README.md` |

## Results

### Android — `flutter build apk --release`

| Field | Value |
|-------|-------|
| Status | **PASS** (host) |
| Command | `./scripts/mobile_device_builds.sh android` |
| Artifact | `mobile/build/app/outputs/flutter-apk/app-release.apk` (~46M; gitignored) |
| SHA-1 | `6dfe4332a618e42488c103564185ece850c7fdfa` |
| Env | `JAVA_HOME` → Homebrew openjdk@17; `ANDROID_HOME` → `/opt/homebrew/share/android-commandlinetools` |

### iOS — `flutter build ios --release --no-codesign`

| Field | Value |
|-------|-------|
| Status | **Host SKIP** (soft gap) — CLT-only; full Xcode.app not installed |
| Reproducible path | CI job `ios-no-codesign` on `macos-latest` in `mobile-device-builds.yml` |
| Expected artifact | `mobile/build/ios/iphoneos/Runner.app` (artifact `sovereignchat-ios-runner-app`) |
| Tracking | GitHub issue for first green CI run + host Xcode soft gap (opened at close) |

No codesign secrets; store distribution out of scope (Roadmap Task 10.1).

## Gates

- `python3 scripts/validate_architecture.py` — **PASS**
- `python3 scripts/check_documentation.py` — **PASS**
- Coverage harness unchanged (no Rust crate changes)

## Checklist

`_config/verification-qa-checklist.md` Platform builds:

- [x] APK — host evidence above
- [x] iOS `--no-codesign` — CI path is the documented reproducible path; host impossible without full Xcode (soft gap, not faked green)

## Security

No signing keys, tokens, or PII in logs or these notes.
