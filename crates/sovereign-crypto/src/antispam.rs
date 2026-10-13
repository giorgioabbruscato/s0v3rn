//! Stranger rate limiting, spam reports, and behavioral fingerprints (Sprint 2 Task 2.4).

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::CryptoError;

/// Sliding window for stranger-message accounting.
pub const RATE_WINDOW: Duration = Duration::from_secs(60 * 60);
/// Soft threshold before progressive delay applies.
pub const STRANGER_SOFT_LIMIT: u32 = 50;
/// Extra delay per message above the soft limit.
pub const DELAY_STEP: Duration = Duration::from_millis(200);
/// Cap on progressive delay.
pub const DELAY_CAP: Duration = Duration::from_secs(30);
/// Distinct reporters required for a community difficulty boost.
pub const COMMUNITY_REPORT_THRESHOLD: usize = 5;
/// PoW difficulty multiplier after community confirmation.
pub const COMMUNITY_DIFFICULTY_MULTIPLIER: f64 = 10.0;

/// Outcome of recording a stranger send attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RateLimitDecision {
    count: u32,
    delay: Duration,
}

impl RateLimitDecision {
    /// Number of stranger sends to this peer inside the current window (including this one).
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Progressive delay the client should wait before sending (zero if under soft limit).
    pub fn delay(&self) -> Duration {
        self.delay
    }
}

/// Tracks stranger sends per opaque peer key in a one-hour sliding window.
///
/// # Examples
///
/// ```
/// use std::time::Instant;
/// use sovereign_crypto::antispam::StrangerRateLimiter;
///
/// let mut limiter = StrangerRateLimiter::new();
/// let d = limiter.record_send(b"peer", Instant::now()).unwrap();
/// assert_eq!(d.count(), 1);
/// assert!(d.delay().is_zero());
/// ```
///
/// # Security
///
/// Peer keys must be opaque (public IDs or digests)—never phone numbers or emails.
#[derive(Debug, Default)]
pub struct StrangerRateLimiter {
    /// SHA-256(peer_id) → send timestamps still inside the window.
    sends: HashMap<[u8; 32], Vec<Instant>>,
}

impl StrangerRateLimiter {
    /// Empty limiter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a send to an opaque peer and return the progressive-delay decision.
    ///
    /// # Errors
    ///
    /// [`CryptoError::InvalidParameter`] if `peer_id` is empty.
    pub fn record_send(
        &mut self,
        peer_id: &[u8],
        now: Instant,
    ) -> Result<RateLimitDecision, CryptoError> {
        if peer_id.is_empty() {
            return Err(CryptoError::InvalidParameter);
        }
        let key = hash_id(peer_id);
        let entry = self.sends.entry(key).or_default();
        entry.retain(|t| now.duration_since(*t) <= RATE_WINDOW);
        entry.push(now);
        let count = entry.len() as u32;
        Ok(RateLimitDecision {
            count,
            delay: progressive_delay(count),
        })
    }
}

/// In-memory spam report book keyed by opaque identities.
///
/// # Security
///
/// Reporter and reportee IDs must be opaque. One vote per (reporter, reportee) pair.
#[derive(Debug, Default)]
pub struct SpamReportBook {
    /// reportee_hash → set of reporter_hash
    reports: HashMap<[u8; 32], HashSet<[u8; 32]>>,
}

impl SpamReportBook {
    /// Empty book.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a spam report. Returns the unique-reporter count for `reportee` after the vote.
    ///
    /// # Errors
    ///
    /// [`CryptoError::InvalidParameter`] if either ID is empty.
    pub fn report(&mut self, reporter: &[u8], reportee: &[u8]) -> Result<usize, CryptoError> {
        if reporter.is_empty() || reportee.is_empty() {
            return Err(CryptoError::InvalidParameter);
        }
        let rep_h = hash_id(reporter);
        let tee_h = hash_id(reportee);
        let set = self.reports.entry(tee_h).or_default();
        set.insert(rep_h);
        Ok(set.len())
    }

    /// PoW difficulty multiplier for `reportee` (`10.0` after 5 unique reports, else `1.0`).
    pub fn difficulty_multiplier(&self, reportee: &[u8]) -> f64 {
        if reportee.is_empty() {
            return 1.0;
        }
        let tee_h = hash_id(reportee);
        let count = self.reports.get(&tee_h).map(HashSet::len).unwrap_or(0);
        if count >= COMMUNITY_REPORT_THRESHOLD {
            COMMUNITY_DIFFICULTY_MULTIPLIER
        } else {
            1.0
        }
    }
}

/// One-way behavioral fingerprint from coarse timing features (no PII).
///
/// # Examples
///
/// ```
/// use sovereign_crypto::antispam::behavioral_fingerprint;
///
/// let a = behavioral_fingerprint(&[120, 130, 125], 14);
/// let b = behavioral_fingerprint(&[120, 130, 125], 14);
/// assert_eq!(a, b);
/// ```
pub fn behavioral_fingerprint(typing_interval_ms: &[u32], active_hour_utc: u8) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"SovereignChat_behavior_v1");
    hasher.update([active_hour_utc]);
    for ms in typing_interval_ms {
        hasher.update(ms.to_le_bytes());
    }
    let out = hasher.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

fn progressive_delay(count: u32) -> Duration {
    if count <= STRANGER_SOFT_LIMIT {
        return Duration::ZERO;
    }
    let over = u64::from(count - STRANGER_SOFT_LIMIT);
    let step_ms = DELAY_STEP.as_millis() as u64;
    let raw = Duration::from_millis(over.saturating_mul(step_ms));
    raw.min(DELAY_CAP)
}

fn hash_id(id: &[u8]) -> [u8; 32] {
    let out = Sha256::digest(id);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_threshold_has_zero_delay() {
        let mut limiter = StrangerRateLimiter::new();
        let start = Instant::now();
        for i in 0..STRANGER_SOFT_LIMIT {
            let d = limiter
                .record_send(b"peer-a", start + Duration::from_secs(i as u64))
                .unwrap();
            assert!(d.delay().is_zero(), "count {}", d.count());
        }
        let d = limiter
            .record_send(b"peer-a", start + Duration::from_secs(60))
            .unwrap();
        assert_eq!(d.count(), STRANGER_SOFT_LIMIT + 1);
        assert_eq!(d.delay(), DELAY_STEP);
    }

    #[test]
    fn delay_caps_at_thirty_seconds() {
        let mut limiter = StrangerRateLimiter::new();
        let start = Instant::now();
        let mut last = RateLimitDecision {
            count: 0,
            delay: Duration::ZERO,
        };
        for i in 0..300 {
            last = limiter
                .record_send(b"flood", start + Duration::from_millis(i))
                .unwrap();
        }
        assert_eq!(last.delay(), DELAY_CAP);
    }

    #[test]
    fn old_sends_expire_from_window() {
        let mut limiter = StrangerRateLimiter::new();
        let start = Instant::now();
        for i in 0..10 {
            limiter
                .record_send(b"peer", start + Duration::from_secs(i))
                .unwrap();
        }
        // Advance far enough that even the newest prior send (start+9s) is outside the window.
        let later = start + RATE_WINDOW + Duration::from_secs(20);
        let d = limiter.record_send(b"peer", later).unwrap();
        assert_eq!(d.count(), 1);
        assert!(d.delay().is_zero());
    }

    #[test]
    fn empty_peer_rejected() {
        let mut limiter = StrangerRateLimiter::new();
        assert!(matches!(
            limiter.record_send(b"", Instant::now()),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn five_reports_boost_difficulty() {
        let mut book = SpamReportBook::new();
        for i in 0..4u8 {
            assert_eq!(book.report(&[i], b"bad").unwrap(), (i as usize) + 1);
            assert_eq!(book.difficulty_multiplier(b"bad"), 1.0);
        }
        assert_eq!(book.report(&[4], b"bad").unwrap(), 5);
        assert_eq!(book.difficulty_multiplier(b"bad"), 10.0);
        // Duplicate reporter does not increase.
        assert_eq!(book.report(&[4], b"bad").unwrap(), 5);
        assert_eq!(book.difficulty_multiplier(b""), 1.0);
    }

    #[test]
    fn report_rejects_empty_ids() {
        let mut book = SpamReportBook::new();
        assert!(matches!(
            book.report(b"", b"x"),
            Err(CryptoError::InvalidParameter)
        ));
        assert!(matches!(
            book.report(b"x", b""),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn fingerprint_is_deterministic_and_sensitive() {
        let a = behavioral_fingerprint(&[10, 20, 30], 8);
        let b = behavioral_fingerprint(&[10, 20, 30], 8);
        let c = behavioral_fingerprint(&[10, 20, 31], 8);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
