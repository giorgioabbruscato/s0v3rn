//! Cover traffic scheduler foundation (Sprint 3 Task 3.6).

use std::time::Duration;

use crate::NetworkError;

/// Cover traffic intensity presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverMode {
    /// Aggressive cover; target ~40% extra radio/energy budget.
    Max,
    /// Balanced; ~15%.
    Balanced,
    /// Power-saver; ~5%.
    Power,
    /// Explicitly disabled.
    Off,
}

impl CoverMode {
    /// Documented battery impact fraction (negative = drain multiplier vs baseline idle).
    pub fn battery_impact(&self) -> f64 {
        match self {
            CoverMode::Max => -0.40,
            CoverMode::Balanced => -0.15,
            CoverMode::Power => -0.05,
            CoverMode::Off => 0.0,
        }
    }

    /// Mean inter-packet interval for synthetic cover blobs.
    pub fn interval(&self) -> Duration {
        match self {
            CoverMode::Max => Duration::from_millis(250),
            CoverMode::Balanced => Duration::from_secs(2),
            CoverMode::Power => Duration::from_secs(10),
            CoverMode::Off => Duration::from_secs(u64::MAX / 4),
        }
    }
}

/// Runtime policy for when cover traffic may run.
#[derive(Clone, Debug, PartialEq)]
pub struct CoverPolicy {
    /// Active mode.
    pub mode: CoverMode,
    /// Battery percent 0..=100.
    pub battery_percent: u8,
    /// True when on Wi-Fi (vs cellular).
    pub on_wifi: bool,
    /// When true, cover only runs on Wi-Fi.
    pub wifi_only: bool,
}

impl CoverPolicy {
    /// Whether cover packets should be emitted now.
    pub fn should_emit(&self) -> bool {
        if self.mode == CoverMode::Off {
            return false;
        }
        if self.battery_percent < 20 {
            return false;
        }
        if self.wifi_only && !self.on_wifi {
            return false;
        }
        true
    }

    /// Build a fixed-size cover blob indistinguishable in length from an onion packet.
    pub fn cover_blob(&self) -> Result<Vec<u8>, NetworkError> {
        if !self.should_emit() {
            return Err(NetworkError::InvalidParameter);
        }
        // Same wire size as onion packets (padding of pseudo-random bytes from a counter pad).
        let mode_tag = match self.mode {
            CoverMode::Max => 1u8,
            CoverMode::Balanced => 2,
            CoverMode::Power => 3,
            CoverMode::Off => 0,
        };
        let mut out = vec![0u8; crate::ONION_PACKET_SIZE];
        for (i, b) in out.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(31).wrapping_add(mode_tag);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ONION_PACKET_SIZE;

    #[test]
    fn battery_impacts_match_spec() {
        assert_eq!(CoverMode::Max.battery_impact(), -0.40);
        assert_eq!(CoverMode::Balanced.battery_impact(), -0.15);
        assert_eq!(CoverMode::Power.battery_impact(), -0.05);
    }

    #[test]
    fn disables_below_20_percent_battery() {
        let mut p = CoverPolicy {
            mode: CoverMode::Balanced,
            battery_percent: 19,
            on_wifi: true,
            wifi_only: false,
        };
        assert!(!p.should_emit());
        p.battery_percent = 20;
        assert!(p.should_emit());
    }

    #[test]
    fn wifi_only_respected() {
        let p = CoverPolicy {
            mode: CoverMode::Max,
            battery_percent: 50,
            on_wifi: false,
            wifi_only: true,
        };
        assert!(!p.should_emit());
        let p2 = CoverPolicy {
            on_wifi: true,
            ..p
        };
        assert!(p2.should_emit());
        let blob = p2.cover_blob().unwrap();
        assert_eq!(blob.len(), ONION_PACKET_SIZE);
    }

    #[test]
    fn cover_blob_same_size_as_onion() {
        let p = CoverPolicy {
            mode: CoverMode::Power,
            battery_percent: 80,
            on_wifi: true,
            wifi_only: false,
        };
        assert_eq!(p.cover_blob().unwrap().len(), ONION_PACKET_SIZE);
    }
}
