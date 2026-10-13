# SovereignChat mobile (Flutter)

Privacy-first messenger client. Cryptography stays in Rust FFI; Dart must not implement crypto.

## Toolchain pins (FEAT-044)

| Tool | Pin / note |
|------|------------|
| Flutter | **3.47.7** stable (matches CI `FLUTTER_VERSION`) |
| Dart | 3.13.5 (from Flutter SDK) |
| JDK | 17 (Temurin or Homebrew `openjdk@17`) |
| Android SDK | Platform **36**, Build-Tools **36.0.0** (+ 28.0.3 for Flutter doctor), NDK **28.2.13676358** |
| iOS | Full **Xcode** (not Command Line Tools alone); build with `--no-codesign` for CI/lab |

## Device builds (FEAT/TASK-044)

### CI (authoritative for both platforms)

Workflow: [`.github/workflows/mobile-device-builds.yml`](../.github/workflows/mobile-device-builds.yml)

- `android-apk`: `flutter build apk --release` on `ubuntu-latest`
- `ios-no-codesign`: `flutter build ios --release --no-codesign` on `macos-latest`
- Artifacts uploaded for M5 consumption (unsigned / debug-signed only; no store secrets)

### Host script

```bash
# From repo root — skips platforms whose toolchain is missing unless --strict
./scripts/mobile_device_builds.sh          # both
./scripts/mobile_device_builds.sh android
./scripts/mobile_device_builds.sh ios
```

Expected artifacts:

- Android: `mobile/build/app/outputs/flutter-apk/app-release.apk`
- iOS: `mobile/build/ios/iphoneos/Runner.app`

Evidence: `stages/03_verify/output/verify-notes-feat-044.md`

## Tests

```bash
cd mobile && flutter test
```

## Out of scope here

App Store / Play Store codesign and upload (Roadmap Task 10.1).
