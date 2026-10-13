# Manual QA protocol — FEAT-045 / TASK-045

**Date:** 2026-10-14  
**Plugin:** `mobile_scanner` 7.4.2 wired in `mobile/lib/verification/qr_camera_scanner.dart`  
**CI path:** `QrScanSession.simulate` / `onSimulateScan` (no camera hardware)

## Simulate → plugin path

1. Widget tests / CI call `VerificationScreen(scanSession: QrScanSession.simulate(...))` or `onSimulateScan`.
2. Device builds (FEAT-044) use default `useLiveCamera: true` → `QrCameraScannerPage` (`MobileScanner`).
3. Decoded payloads must be `sovvk1:` public verifying keys (`QrPayload`); no Dart crypto.

## Camera / lighting matrix (human-owned)

| Condition | Target | Status |
|-----------|--------|--------|
| Bright indoor | Decode <3s | **WAIVED** — [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) |
| Dim light | Record outcome | **WAIVED** — [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) |
| Glare / outdoor sun | Record outcome | **WAIVED** — [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) |

Post anonymized results on issue #3 when devices are available. No face photos or PII.

## 5-participant usability (human-owned)

| Check | Status |
|-------|--------|
| Read all 6 emoji on small phone | **WAIVED** — [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) |
| Identify match vs mismatch | **WAIVED** — [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) |
| No PII collected | Protocol requires anonymized P1–P5 only |

Automated proxy: `verification_test.dart` emoji visibility on 320×568 viewport (not a substitute for five humans). Feedback issues: [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3), [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4).

## Privacy rules

- Never attach participant names, emails, phone numbers, or face photos.
- QR material is public verifying keys only.
- Do not log private keys, mnemonics, or PINs.
