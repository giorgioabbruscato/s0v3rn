# Store packaging runbook (FEAT-061 / Task 10.1)

**Scope:** readiness only. **Never** automate App Store Connect or Google Play uploads from this repository or agent sessions. Human upload remains waived / tracked: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

## Preconditions

- FEAT-044 device builds green (APK + iOS `--no-codesign` CI path)
- FEAT-052 M6 readiness pack available
- Signing identities and Play/App Store credentials exist **only** on operator machines (not in git)

## Android (Play internal / closed test track)

**TASK-089:** Release builds fail closed without an upload keystore. Lab CI may pass
`-PallowDebugReleaseSigning=true` (explicit; **not** a production claim). Production
upload key material is human-owned: [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13).
Store publish remains [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

1. Operator: create upload keystore **outside** git; fill `keystore.properties` from
   `mobile/android/keystore.properties.example` (gitignored) **or** set
   `ANDROID_UPLOAD_KEYSTORE` / `ANDROID_UPLOAD_KEYSTORE_PASSWORD` /
   `ANDROID_UPLOAD_KEY_ALIAS` / `ANDROID_UPLOAD_KEY_PASSWORD`.
2. Host: `./scripts/build_android_release.sh appbundle` (or `apk`) — no
   `allowDebugReleaseSigning` for store candidates. TASK-101 enables R8 +
   `--obfuscate --split-debug-info`.
3. Verify: `./scripts/check_android_release_signing.sh --require-apk path/to/app-release.apk`
   (must not show `CN=Android Debug`).
4. Archive privately (never git): `mobile/build/debug-info/` +
   `mobile/build/app/outputs/mapping/release/mapping.txt` for crash symbolication.
5. CI: `.github/workflows/android-release-signing.yml` (secrets optional; self-test always).
6. Human: upload AAB to Play Console → internal testing track (never from agent/CI).
7. Record versionName/versionCode in release notes (no PII).
8. Smoke: install from internal track on lab device; run biometric/PIN unlock (FEAT-060).

## iOS (TestFlight)

1. Host with Xcode: archive with distribution certificate (beyond CI `--no-codesign`).
2. Export IPA for App Store Connect.
3. Human: upload via Transporter / Xcode Organizer → TestFlight.
4. Privacy nutrition labels must match `_config/store/privacy-nutrition-labels.md`.

## Desktop (optional companion)

- Tauri release packaging is host-dependent (soft gap #12 for full WebView). Document only; not a store blocker for mobile Task 10.1.

## Dry-run (CI / agents)

```bash
./scripts/store_packaging_dry_run.sh
```

This checks docs/checklists exist and does **not** call store APIs.
