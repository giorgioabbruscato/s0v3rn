# Verify notes — FEAT-068 / TASK-068 (cover Energy Log)

**Date:** 2026-10-14  
**Status:** Proposed (soft gap — no physical device)

## Agent-doable prep (Done)

- FEAT/TASK-068 promoted to `_config/` with explicit soft-gap section
- `./scripts/cover_battery_profile.sh` — PASS (synthetic)
- Device result template below; methodology in `cover-battery-profile.md`

## Soft gap

| Residual | Why | Tracker |
|----------|-----|---------|
| Android batterystats / iOS Energy Log | No adb device / farm on this host | [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) |

**Do not mark FEAT-068 Done** from Simulator or synthetic alone.

## Device results template (fill when hardware available)

Window ≥15 min, screen-off, Wi-Fi on for wifi_only. Record **mode + relative % delta only** (no serials, accounts, or payloads).

| OS | Mode | Window (min) | Rel. % delta | Confirms beta default? |
|----|------|--------------|--------------|------------------------|
| Android | Balanced | | | |
| Android | Max / Power / Off (optional) | | | |
| iOS | Balanced | | | |

If device ranking contradicts synthetic, update `CoverPolicy::beta_default()` + tests + this report together.

## Related

- `stages/03_verify/output/cover-battery-profile.md` · FEAT-054 · `scripts/cover_battery_profile.sh`
