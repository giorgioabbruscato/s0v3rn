# Camera lighting QA (FEAT-066)

**Scope:** CI proxy for bright/dim/glare matrix + optional live-camera device methodology.  
**No PII:** condition, PASS/FAIL, latency ms, source only — no faces, names, or device serials.

## Host / CI path

| Path | Command / note |
|------|----------------|
| CI proxy | `./scripts/camera_lighting_qa.sh` → `flutter test test/lighting_qa_test.dart` |
| Shared decode | `LightingQaMatrix.runCiProxyBright` / `runCiProxyMatrix` |
| Live latency | `QrCameraScannerPage.lastDecodeLatency` after successful scan |

Host this tick: **no adb device / no Flutter on default PATH** (use `~/flutter/bin`). Soft gap for live optical rows — same pattern as FEAT-054 Energy Log → [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3).

## CI proxy results (engineering Done)

| Condition | Decode | Latency | Source | Notes |
|-----------|--------|---------|--------|-------|
| brightIndoor | PASS | &lt;3s (asserted) | ci-proxy | payload-path; live camera soft gap #3 |
| dim | PASS | same path | ci-proxy | optical dim = device-lab; payload path unchanged |
| glareOutdoor | PASS | same path | ci-proxy | optical glare = device-lab; payload path unchanged |

Widget smoke: QR painted under dim and glare `ColorFilter` matrices (`lighting_qa_test.dart`).

## Device-lab methodology (when hardware available)

1. Install APK / iOS Runner per FEAT-044/051 (`./scripts/mobile_device_builds.sh`).
2. Open Verify → live Scan (`mobile_scanner`); grant camera permission.
3. Display peer `sovvk1:` QR on a second screen or printout.
4. Run three conditions; after each success read `QrCameraScannerPage.lastDecodeLatency` (ms only) or stopwatch from camera open to decode snackbar/pop.
5. Fill the live table below; post anonymized summary on [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3).

### Live camera results template

| Condition | Decode | Latency ms | Platform | Notes |
|-----------|--------|------------|----------|-------|
| brightIndoor | _pending device_ | | Android/iOS | target &lt;3000ms |
| dim | _pending device_ | | | |
| glareOutdoor | _pending device_ | | | |

## Issue #3 comment template (paste when updating)

```text
FEAT-066 engineering Done: CI lighting proxy + runbook shipped.
- Evidence: stages/03_verify/output/camera-lighting-qa.md
- Script: ./scripts/camera_lighting_qa.sh
- Live optical bright/dim/glare still soft-gap until device lab fills the live table (no adb on engineering host this tick).
- No PII in artifacts.
```

## Related

- FEAT-045 plugin wire · FEAT-066 task · checklist `_config/verification-qa-checklist.md`
- Soft gap tracker: [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
