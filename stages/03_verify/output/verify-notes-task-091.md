# Verify notes — TASK-091 Android backup disabled

**Date:** 2026-10-15  
**Commit:** 8c39c5bbde6199d577eed6eec7eee201815ac57a

## Automated

```bash
./scripts/check_android_allow_backup.sh
```

Asserts main `AndroidManifest.xml` has `android:allowBackup="false"`, references
`@xml/backup_rules` + `@xml/data_extraction_rules`, and both XML files exclude
`root` / `file` / `database` / `sharedpref` / `external` (including future
SQLCipher DB files under `database`).

Also run from `.github/workflows/android-release-signing.yml` (gate-self-test).

## Manual device lab (`adb backup`)

With a debug/lab APK installed:

```bash
adb backup -f /tmp/sov_backup.ab -noapk chat.sovereign.sovereignchat
# Expect: empty / near-empty payload or tool reports backup not allowed.
# On API 23+ with allowBackup=false, backup typically produces a tiny/empty archive.
ls -la /tmp/sov_backup.ab
```

Device lab residual: run on physical device when available; CI covers manifest rules.

## SQLCipher (FEAT-047 mobile)

When a client SQLCipher DB lands, keep it under the app `databases/` path so
`domain="database"` exclusions continue to apply. Do **not** re-enable
`allowBackup` for messenger L2.
