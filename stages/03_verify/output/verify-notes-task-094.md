# Verify notes — TASK-094 Android secure storage options

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_android_secure_storage.sh
cd mobile && flutter test test/sovereign_secure_storage_test.dart
```

CI: `.github/workflows/android-release-signing.yml` gate-self-test.

## Emulator prefs negative test (API 23–36)

1. Install debug APK; create identity (PIN + sealed blob).
2. Inspect prefs:

```bash
adb shell run-as chat.sovereign.sovereignchat \
  sh -c 'ls shared_prefs; for f in shared_prefs/*.xml; do echo "== $f"; head -c 400 "$f"; echo; done'
```

3. Expect: no plaintext PIN; sealed payload not stored as obvious cleartext
   `SEAL…` marker bytes; values encrypted under Keystore-backed AES-GCM
   (plugin namespace `chat.sovereign.secure`).

Device lab residual if `run-as` unavailable on release builds — use debug flavor.

## Migration

See `_config/secure-storage-migration.md` (namespace introduction may require
beta re-enroll).
