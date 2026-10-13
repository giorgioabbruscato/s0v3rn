# Verification QA checklist (Sprint 2 Task 2.5)

Manual / lab items that are not fully automatable in CI.

## Automated (CI)

- [x] Rust golden vectors from `SafetyNumber` (`cargo test -p sovereign-crypto --test safety_vectors`)
- [x] Flutter E2E widget test loads vectors and shows matching emoji/digits both key orders
- [x] QR encode/decode of verifying keys

## Platform builds

- [x] `flutter build apk` (Android SDK) — host PASS 2026-10-14; see `stages/03_verify/output/verify-notes-feat-044.md`
- [x] `flutter build ios --no-codesign` (Xcode) — CI path `.github/workflows/mobile-device-builds.yml` (host soft gap: CLT-only); see verify-notes-feat-044

Record results in verify-notes when run.

## Camera / lighting (manual)

- [ ] Scan peer QR in bright indoor light
- [ ] Scan in dim light
- [ ] Scan with glare / outdoor sun
- Target: successful decode in <3 seconds when camera plugin is wired

## User testing (5 participants)

- [ ] Participant can read all 6 emoji on a small phone
- [ ] Participant correctly identifies match vs mismatch
- [ ] No PII collected during the session
- [ ] Feedback filed as GitHub issues

## Notes

Camera scanner plugin wiring may use `mobile_scanner` in a follow-up; current UI provides simulate-scan + QR payload injection for CI.
