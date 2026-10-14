# Cover-traffic battery profile (FEAT-054)

**Scope:** synthetic host/CI harness + optional device methodology.  
**No PII:** mode names, rates, and relative scores only — no payload bytes or user IDs.

## Device / farm path

Host/CI: **synthetic harness only** (no Android/iOS device attached). Real-device batterystats path documented in report; soft gap same pattern as FEAT-044/051.

## Drain vs privacy (synthetic)

| Mode | Doc. impact | pkt/h | Cover MiB/h | Rel. energy | Privacy rank |
|------|-------------|-------|-------------|-------------|--------------|
| Max | -40% | 14400.0 | 56.25 MiB | 1.00 | 4 |
| Balanced | -15% | 1800.0 | 7.03 MiB | 0.20 | 3 |
| Power | -5% | 360.0 | 1.41 MiB | 0.05 | 2 |
| Off | 0% | 0.0 | 0.00 MiB | 0.00 | 1 |

Impact % is the FEAT-019 documented extra battery budget (negative = drain).  
Rel. energy is normalized (Max ≈ 1.0). Privacy rank 4 = most cover.

## Recommended beta defaults

| Setting | Value |
|---------|-------|
| Mode | Balanced |
| wifi_only | true |
| Low-battery gate | emit only if battery ≥ 20% (unchanged) |
| API | `CoverPolicy::beta_default()` |

**Tradeoff:** Balanced + Wi-Fi-only gives mid privacy with ~15% documented impact and ~1.8k pkt/h vs Max (~14k pkt/h, −40%). Prefer Power on constrained devices; Max only for high-threat short sessions.

## Methodology (real devices when available)

1. Install beta APK / iOS Runner (FEAT-044/051 path); enable cover mode under test.
2. Android: `adb shell dumpsys batterystats` before/after fixed window; compare Estimated power use for the app UID — record **mode + % delta only**.
3. iOS: Xcode Energy Log / Instruments Energy Gauge on device (not Simulator for Done claims).
4. Hold screen-off, Wi-Fi on for wifi_only modes; same window length per mode (≥15 min).
5. Soft gap: if no device/farm, ship this synthetic report + host/CI script evidence (FEAT-068 remains Proposed until device rows land).

## Device Energy Log (FEAT-068) — empty until hardware

See `stages/03_verify/output/verify-notes-feat-068.md` for the fill-in table. Tracker: [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10).

## Related

- FEAT-019 cover foundation · FEAT-054 · FEAT-068 · `scripts/cover_battery_profile.sh`
