# Store packaging runbook (FEAT-061 / Task 10.1)

**Scope:** readiness only. **Never** automate App Store Connect or Google Play uploads from this repository or agent sessions. Human upload remains waived / tracked: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

## Preconditions

- FEAT-044 device builds green (APK + iOS `--no-codesign` CI path)
- FEAT-052 M6 readiness pack available
- Signing identities and Play/App Store credentials exist **only** on operator machines (not in git)

## Android (Play internal / closed test track)

1. Host: `cd mobile && flutter build appbundle --release` (or `apk`).
2. Sign with operator keystore via `signingConfigs` / Play App Signing — credentials never committed.
3. Human: upload AAB to Play Console → internal testing track.
4. Record versionName/versionCode in release notes (no PII).
5. Smoke: install from internal track on lab device; run biometric/PIN unlock (FEAT-060).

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
