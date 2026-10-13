//! Sustained multi-peer network load harness (FEAT-053 / Sprint 8 Task 8.1).
//!
//! Extends the FEAT-018 [`crate::testnet`] with percentile latency under 3-hop
//! onion load, swarm failure/reassignment scripting, and baseline reports.
//! Local/in-process only — no cloud targets, no PII in reports.

use std::time::Duration;

use crate::swarm::Swarm;
use crate::testnet::TestNetwork;
use crate::NetworkError;

/// Default onion rounds for a sustained load sample.
pub const DEFAULT_LOAD_ROUNDS: usize = 200;
/// Ciphertext-sized payload for onion load (opaque bytes; not logged).
pub const DEFAULT_PAYLOAD_LEN: usize = 64;

/// Latency percentiles from a sustained run (nanoseconds stored as [`Duration`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LatencyStats {
    /// Sample count that succeeded.
    pub samples: usize,
    /// Failed send attempts during the run.
    pub failures: usize,
    /// Median latency.
    pub p50: Duration,
    /// 95th percentile latency.
    pub p95: Duration,
    /// Maximum observed latency among successes.
    pub max: Duration,
}

/// Swarm failure / reassignment outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwarmFailureReport {
    /// Nodes marked failed before reassignment.
    pub failed_nodes: usize,
    /// Swarm epoch before failure injection.
    pub epoch_before: u64,
    /// Swarm epoch after bump (reassignment).
    pub epoch_after: u64,
    /// Whether post-failure onion e2e succeeded on remaining peers.
    pub onion_ok_after: bool,
    /// Whether swarm membership changed after epoch bump.
    pub membership_changed: bool,
    /// Onion e2e latency after recovery (if ok).
    pub recovery_latency: Option<Duration>,
}

/// Aggregated baseline for verify-notes / capacity planning.
#[derive(Clone, Debug)]
pub struct LoadBaselineReport {
    /// Peer count in the harness.
    pub peers: usize,
    /// Onion hop count (fixed 3-hop design).
    pub hops: usize,
    /// Sustained onion load stats.
    pub sustained: LatencyStats,
    /// Swarm failure / reassignment scenario.
    pub swarm_failure: SwarmFailureReport,
}

/// Compute percentile from a **sorted** slice of durations.
///
/// `percentile` is in `0.0..=100.0`. Empty input → zero duration.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use sovereign_network::load_harness::percentile;
/// let v = [Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(10)];
/// assert_eq!(percentile(&v, 50.0), Duration::from_millis(2));
/// ```
pub fn percentile(sorted: &[Duration], percentile: f64) -> Duration {
    if sorted.is_empty() {
        return Duration::ZERO;
    }
    let p = percentile.clamp(0.0, 100.0);
    // Nearest-rank: ceil(p/100 * n) - 1
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    let idx = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

/// Configuration for a sustained onion load run.
#[derive(Clone, Debug)]
pub struct LoadConfig {
    /// Number of successful-or-attempted onion sends.
    pub rounds: usize,
    /// Opaque payload length (ciphertext stand-in).
    pub payload_len: usize,
}

impl Default for LoadConfig {
    fn default() -> Self {
        Self {
            rounds: DEFAULT_LOAD_ROUNDS,
            payload_len: DEFAULT_PAYLOAD_LEN,
        }
    }
}

impl LoadConfig {
    /// Override from env: `SOVEREIGN_LOAD_ROUNDS`, `SOVEREIGN_LOAD_PAYLOAD_LEN`.
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        if let Ok(v) = std::env::var("SOVEREIGN_LOAD_ROUNDS") {
            if let Ok(n) = v.parse::<usize>() {
                cfg.rounds = n;
            }
        }
        if let Ok(v) = std::env::var("SOVEREIGN_LOAD_PAYLOAD_LEN") {
            if let Ok(n) = v.parse::<usize>() {
                cfg.payload_len = n.max(1).min(900);
            }
        }
        cfg
    }
}

impl TestNetwork {
    /// Sustained multi-peer 3-hop onion load; returns p50/p95 (no PII).
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError`] only if the network cannot run at all (empty).
    /// Per-round peel failures increment `failures` and are skipped for percentiles.
    pub fn sustained_onion_load(&mut self, cfg: &LoadConfig) -> Result<LatencyStats, NetworkError> {
        if self.nodes.is_empty() || cfg.rounds == 0 {
            return Err(NetworkError::InvalidParameter);
        }
        let payload = vec![0xABu8; cfg.payload_len];
        let mut samples: Vec<Duration> = Vec::with_capacity(cfg.rounds);
        let mut failures = 0usize;
        for i in 0..cfg.rounds {
            // Vary destination key so route selection / cache diversifies across peers.
            let mut tagged = payload.clone();
            tagged[0] = (i & 0xff) as u8;
            match self.send_onion_e2e(&tagged) {
                Ok((out, elapsed)) => {
                    if out != tagged {
                        failures += 1;
                    } else {
                        samples.push(elapsed);
                    }
                }
                Err(_) => failures += 1,
            }
        }
        samples.sort();
        Ok(LatencyStats {
            samples: samples.len(),
            failures,
            p50: percentile(&samples, 50.0),
            p95: percentile(&samples, 95.0),
            max: samples.last().copied().unwrap_or(Duration::ZERO),
        })
    }

    /// Fail `fail_count` peers, bump swarm epoch (reassignment), prove onion still works.
    ///
    /// # Errors
    ///
    /// Returns [`NetworkError::InvalidParameter`] when the directory is too small.
    pub fn swarm_failure_reassignment(
        &mut self,
        fail_count: usize,
    ) -> Result<SwarmFailureReport, NetworkError> {
        let dir_ids: Vec<Vec<u8>> = self.nodes.iter().map(|n| n.relay.id.clone()).collect();
        let before = Swarm::for_user_epoch(b"load-user", &dir_ids, 1)?;
        self.fail_nodes(fail_count);
        let after = Swarm::for_user_epoch(b"load-user", &dir_ids, 2)?;
        let membership_changed = before.nodes != after.nodes;
        let (onion_ok_after, recovery_latency) = match self.send_onion_e2e(b"post-fail-cipher") {
            Ok((_, d)) => (true, Some(d)),
            Err(_) => (false, None),
        };
        Ok(SwarmFailureReport {
            failed_nodes: fail_count.min(self.nodes.len()),
            epoch_before: before.epoch,
            epoch_after: after.epoch,
            onion_ok_after,
            membership_changed,
            recovery_latency,
        })
    }

    /// Full FEAT-053 baseline: sustained load + swarm failure scenario.
    pub fn run_baseline(&mut self, cfg: &LoadConfig) -> Result<LoadBaselineReport, NetworkError> {
        let sustained = self.sustained_onion_load(cfg)?;
        // Fresh net for failure scenario so sustained stats are not contaminated.
        let mut failure_net = TestNetwork::new_ten_nodes();
        let swarm_failure = failure_net.swarm_failure_reassignment(3)?;
        Ok(LoadBaselineReport {
            peers: self.nodes.len(),
            hops: crate::ONION_HOPS,
            sustained,
            swarm_failure,
        })
    }
}

impl LoadBaselineReport {
    /// Markdown report for verify-notes (no PII, no ciphertext bodies).
    pub fn to_markdown(&self) -> String {
        let rec = self
            .swarm_failure
            .recovery_latency
            .map(|d| format!("{d:?}"))
            .unwrap_or_else(|| "n/a".into());
        format!(
            r#"# Network load baseline (FEAT-053)

**Scope:** local in-process harness only (no cloud).  
**Peers:** {peers} · **Hops:** {hops}

## Sustained 3-hop onion load

| Metric | Value |
|--------|-------|
| Samples (ok) | {samples} |
| Failures | {failures} |
| p50 | {p50:?} |
| p95 | {p95:?} |
| max | {max:?} |

## Swarm failure / reassignment

| Metric | Value |
|--------|-------|
| Failed nodes | {failed} |
| Epoch before → after | {eb} → {ea} |
| Membership changed | {changed} |
| Onion ok after | {ok} |
| Recovery latency | {rec} |

## Notes

- Traffic is opaque ciphertext-sized bytes; report contains no sovereign IDs or plaintext.
- Extends FEAT-018 ten-node testnet with percentiles + scripted reassignment.
"#,
            peers = self.peers,
            hops = self.hops,
            samples = self.sustained.samples,
            failures = self.sustained.failures,
            p50 = self.sustained.p50,
            p95 = self.sustained.p95,
            max = self.sustained.max,
            failed = self.swarm_failure.failed_nodes,
            eb = self.swarm_failure.epoch_before,
            ea = self.swarm_failure.epoch_after,
            changed = self.swarm_failure.membership_changed,
            ok = self.swarm_failure.onion_ok_after,
            rec = rec,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_p50_p95() {
        let mut v: Vec<Duration> = (1..=100).map(|i| Duration::from_micros(i)).collect();
        v.sort();
        assert_eq!(percentile(&v, 50.0), Duration::from_micros(50));
        assert_eq!(percentile(&v, 95.0), Duration::from_micros(95));
        assert_eq!(percentile(&[], 50.0), Duration::ZERO);
    }

    #[test]
    fn sustained_multi_peer_load_records_percentiles() {
        let mut net = TestNetwork::new_ten_nodes();
        let stats = net
            .sustained_onion_load(&LoadConfig {
                rounds: 50,
                payload_len: 32,
            })
            .unwrap();
        assert!(stats.samples >= 45, "too many failures: {stats:?}");
        assert!(stats.p50 <= stats.p95);
        assert!(stats.p95 < Duration::from_secs(2));
    }

    #[test]
    fn swarm_failure_reassignment_scripted() {
        let mut net = TestNetwork::new_ten_nodes();
        let report = net.swarm_failure_reassignment(3).unwrap();
        assert_eq!(report.failed_nodes, 3);
        assert_eq!(report.epoch_before, 1);
        assert_eq!(report.epoch_after, 2);
        assert!(report.membership_changed);
        assert!(report.onion_ok_after);
        assert!(report.recovery_latency.is_some());
    }

    #[test]
    fn baseline_report_markdown_has_no_pii_markers() {
        let mut net = TestNetwork::new_ten_nodes();
        let report = net
            .run_baseline(&LoadConfig {
                rounds: 20,
                payload_len: 16,
            })
            .unwrap();
        let md = report.to_markdown();
        assert!(md.contains("p50"));
        assert!(md.contains("p95"));
        assert!(md.contains("Swarm failure"));
        assert!(!md.contains("Sov_"));
        assert!(!md.contains("password"));
        assert!(!md.contains("mnemonic"));
    }
}
