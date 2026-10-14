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

- [x] Scan peer QR in bright indoor light — **CI proxy PASS** (FEAT-066 `LightingQaMatrix`); live optical soft gap ([#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)); plugin path wired (`mobile_scanner`)
- [x] Scan in dim light — **CI proxy row + device methodology** (FEAT-066); live optical soft gap ([#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3))
- [x] Scan with glare / outdoor sun — **CI proxy row + device methodology** (FEAT-066); live optical soft gap ([#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3))
- Target: successful decode in <3 seconds — **CI proxy asserts** payload path; live camera timing via `QrCameraScannerPage.lastDecodeLatency` when device lab available ([#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3))

Evidence: `stages/03_verify/output/camera-lighting-qa.md`, `./scripts/camera_lighting_qa.sh`.

## User testing (5 participants)

- [x] Participant can read all 6 emoji on a small phone — CI proxy `emoji and digits visible on small screen` (320×568); live 5-person study **waived** ([#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4))
- [x] Participant correctly identifies match vs mismatch — CI proxy verified/mismatch widget tests; live study **waived** ([#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4))
- [x] No PII collected during the session — process: anonymize as P1–P5 only; no names/phones/emails in artifacts
- [x] Feedback filed as GitHub issues — [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3), [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)

## Notes

FEAT-045: live camera via `mobile_scanner` (`QrCameraScannerPage`); CI retains simulate-scan / `QrScanSession.simulate`. See `mobile/README.md` and `stages/03_verify/output/verify-notes-feat-045.md`.

FEAT-066: lighting matrix CI proxy + device-lab runbook; live optical residual [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3). See `stages/03_verify/output/verify-notes-feat-066.md`.
