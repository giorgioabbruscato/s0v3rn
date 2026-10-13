//! Cover-traffic battery profiling harness (FEAT-054 / Sprint 8 Task 8.2).
//!
//! Provides a **synthetic / host-CI** energy model from [`CoverMode`] intervals and
//! documented impact fractions, plus recommended beta defaults. Real-device
//! batterystats runs are optional (soft gap when no handset/farm).
//!
//! Reports never include PII, cover payload bytes, or sovereign IDs.

use crate::cover::{CoverMode, CoverPolicy};
use crate::ONION_PACKET_SIZE;

/// Modes profiled for drain vs privacy tradeoffs.
pub const PROFILE_MODES: [CoverMode; 4] = [
    CoverMode::Max,
    CoverMode::Balanced,
    CoverMode::Power,
    CoverMode::Off,
];

/// Per-mode synthetic profile row (no PII).
#[derive(Clone, Debug, PartialEq)]
pub struct ModeBatteryProfile {
    /// Cover mode.
    pub mode: CoverMode,
    /// Documented relative battery impact (negative = extra drain vs idle).
    pub documented_impact: f64,
    /// Estimated cover packets per hour at mean interval (0 if Off).
    pub packets_per_hour: f64,
    /// Estimated bytes/hour of cover blobs (onion-sized).
    pub bytes_per_hour: f64,
    /// Synthetic relative energy score (0 = Off; higher = more drain). Normalized so Max ≈ 1.0.
    pub relative_energy: f64,
    /// Privacy rank (4 = Max most cover, 1 = Off).
    pub privacy_rank: u8,
}

impl CoverMode {
    /// Stable name for reports / CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            CoverMode::Max => "Max",
            CoverMode::Balanced => "Balanced",
            CoverMode::Power => "Power",
            CoverMode::Off => "Off",
        }
    }

    /// Privacy rank for tradeoff tables (higher = more cover / better traffic analysis resistance).
    pub fn privacy_rank(self) -> u8 {
        match self {
            CoverMode::Max => 4,
            CoverMode::Balanced => 3,
            CoverMode::Power => 2,
            CoverMode::Off => 1,
        }
    }
}

/// Estimated cover packets emitted per hour for `mode` (mean interval).
pub fn packets_per_hour(mode: CoverMode) -> f64 {
    if mode == CoverMode::Off {
        return 0.0;
    }
    let secs = mode.interval().as_secs_f64();
    if secs <= 0.0 || !secs.is_finite() {
        return 0.0;
    }
    3600.0 / secs
}

/// Synthetic relative energy in `0.0..=1.0` (Max = 1.0, Off = 0.0).
///
/// Combines packet rate with |documented impact| so short intervals dominate.
pub fn relative_energy(mode: CoverMode) -> f64 {
    let max_pph = packets_per_hour(CoverMode::Max);
    if max_pph <= 0.0 {
        return 0.0;
    }
    let rate = packets_per_hour(mode) / max_pph;
    let impact = mode.battery_impact().abs() / CoverMode::Max.battery_impact().abs().max(1e-9);
    (0.7 * rate + 0.3 * impact).clamp(0.0, 1.0)
}

/// Profile all cover modes (synthetic host/CI harness).
pub fn profile_all_modes() -> Vec<ModeBatteryProfile> {
    PROFILE_MODES
        .iter()
        .copied()
        .map(|mode| {
            let pph = packets_per_hour(mode);
            ModeBatteryProfile {
                mode,
                documented_impact: mode.battery_impact(),
                packets_per_hour: pph,
                bytes_per_hour: pph * ONION_PACKET_SIZE as f64,
                relative_energy: relative_energy(mode),
                privacy_rank: mode.privacy_rank(),
            }
        })
        .collect()
}

/// Recommended beta defaults: Balanced cover, Wi-Fi-only, emit only when battery ≥20%.
///
/// Rationale: Max drains too aggressively for always-on beta; Power under-covers on
/// cellular-capable paths; Off removes cover. Wi-Fi-only avoids cellular radio churn.
pub fn recommended_beta_policy() -> CoverPolicy {
    CoverPolicy {
        mode: CoverMode::Balanced,
        battery_percent: 100,
        on_wifi: true,
        wifi_only: true,
    }
}

impl CoverPolicy {
    /// Beta-recommended defaults (FEAT-054).
    pub fn beta_default() -> Self {
        recommended_beta_policy()
    }
}

/// Markdown tradeoff report for verify-notes (no PII).
pub fn profile_report_markdown(profiles: &[ModeBatteryProfile], device_note: &str) -> String {
    let mut rows = String::new();
    for p in profiles {
        rows.push_str(&format!(
            "| {} | {:.0}% | {:.1} | {:.2} MiB | {:.2} | {} |\n",
            p.mode.as_str(),
            p.documented_impact * 100.0,
            p.packets_per_hour,
            p.bytes_per_hour / (1024.0 * 1024.0),
            p.relative_energy,
            p.privacy_rank,
        ));
    }
    let beta = recommended_beta_policy();
    format!(
        r#"# Cover-traffic battery profile (FEAT-054)

**Scope:** synthetic host/CI harness + optional device methodology.  
**No PII:** mode names, rates, and relative scores only — no payload bytes or user IDs.

## Device / farm path

{device_note}

## Drain vs privacy (synthetic)

| Mode | Doc. impact | pkt/h | Cover MiB/h | Rel. energy | Privacy rank |
|------|-------------|-------|-------------|-------------|--------------|
{rows}
Impact % is the FEAT-019 documented extra battery budget (negative = drain).  
Rel. energy is normalized (Max ≈ 1.0). Privacy rank 4 = most cover.

## Recommended beta defaults

| Setting | Value |
|---------|-------|
| Mode | {mode} |
| wifi_only | {wifi} |
| Low-battery gate | emit only if battery ≥ 20% (unchanged) |
| API | `CoverPolicy::beta_default()` |

**Tradeoff:** Balanced + Wi-Fi-only gives mid privacy with ~15% documented impact and ~1.8k pkt/h vs Max (~14k pkt/h, −40%). Prefer Power on constrained devices; Max only for high-threat short sessions.

## Methodology (real devices when available)

1. Install beta APK / iOS Runner (FEAT-044/051 path); enable cover mode under test.
2. Android: `adb shell dumpsys batterystats` before/after fixed window; compare Estimated power use for the app UID — record **mode + % delta only**.
3. iOS: Xcode Energy Log / Instruments Energy Gauge on device (not Simulator for Done claims).
4. Hold screen-off, Wi-Fi on for wifi_only modes; same window length per mode (≥15 min).
5. Soft gap: if no device/farm, ship this synthetic report + host/CI script evidence.

## Related

- FEAT-019 cover foundation · FEAT-054 task · `scripts/cover_battery_profile.sh`
"#,
        device_note = device_note,
        rows = rows,
        mode = beta.mode.as_str(),
        wifi = beta.wifi_only,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_per_hour_orders_modes() {
        assert!(packets_per_hour(CoverMode::Max) > packets_per_hour(CoverMode::Balanced));
        assert!(packets_per_hour(CoverMode::Balanced) > packets_per_hour(CoverMode::Power));
        assert_eq!(packets_per_hour(CoverMode::Off), 0.0);
    }

    #[test]
    fn relative_energy_max_highest_off_zero() {
        let max_e = relative_energy(CoverMode::Max);
        let bal_e = relative_energy(CoverMode::Balanced);
        let off_e = relative_energy(CoverMode::Off);
        assert!((max_e - 1.0).abs() < 0.05, "{max_e}");
        assert!(bal_e < max_e);
        assert_eq!(off_e, 0.0);
    }

    #[test]
    fn beta_default_is_balanced_wifi_only() {
        let p = CoverPolicy::beta_default();
        assert_eq!(p.mode, CoverMode::Balanced);
        assert!(p.wifi_only);
        assert!(p.should_emit());
    }

    #[test]
    fn report_has_tradeoffs_and_no_pii() {
        let profiles = profile_all_modes();
        assert_eq!(profiles.len(), 4);
        let md = profile_report_markdown(&profiles, "Host: synthetic only (no device attached).");
        assert!(md.contains("Balanced"));
        assert!(md.contains("Recommended beta"));
        assert!(!md.contains("Sov_"));
        assert!(!md.contains("mnemonic"));
        assert!(!md.contains("@"));
    }
}
