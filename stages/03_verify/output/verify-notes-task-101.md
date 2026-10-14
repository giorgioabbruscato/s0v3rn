# Verify notes — TASK-101 R8 + Dart obfuscation

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_r8_dart_obfuscation.sh
./scripts/build_android_release.sh apk -- -PallowDebugReleaseSigning=true
```

## Evidence (this host)

- Lab release APK built successfully with `--obfuscate --split-debug-info`.
- R8 `mapping.txt` present (~28 MB, ~240k rename lines).
- Dart symbols: `app.android-arm.symbols`, `arm64`, `x64` under `build/debug-info/`.
- App MethodChannel classes kept by design (`chat.sovereign.sovereignchat.*`).

## Symbolication dry-run

```bash
# After collecting an obfuscated stack:
flutter symbolize -d mobile/build/debug-info/app.android-arm64.symbols -i stack.txt
```

Archive `debug-info/` + `mapping/release/` privately (CI artifact retention or operator vault). **Never commit.**

## Soft gaps

- Flutter may warn about unobfuscated DWARF in packaged ELF (native/Rust). Optional strip follow-up.
- Store-signed APK path still needs human upload key (#13).
