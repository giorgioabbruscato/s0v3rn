//! Hash-based proof-of-work for anti-spam (Sprint 2 Task 2.3).

use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

use crate::CryptoError;

/// Phase 1 base difficulty before device / reputation / trust scaling.
pub const BASE_DIFFICULTY: u32 = 1_000;
/// Inclusive lower clamp for PoW difficulty.
pub const MIN_DIFFICULTY: u32 = 100;
/// Inclusive upper clamp for PoW difficulty.
pub const MAX_DIFFICULTY: u32 = 50_000;

/// Opaque challenge bytes the prover must bind work to (e.g. message digest).
///
/// # Security
///
/// Do not put PII into challenges—use opaque identifiers or cryptographic digests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowChallenge {
    bytes: Vec<u8>,
}

impl PowChallenge {
    /// Create a challenge from non-empty bytes.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::InvalidParameter`] if `bytes` is empty.
    pub fn new(bytes: impl AsRef<[u8]>) -> Result<Self, CryptoError> {
        let bytes = bytes.as_ref();
        if bytes.is_empty() {
            return Err(CryptoError::InvalidParameter);
        }
        Ok(Self {
            bytes: bytes.to_vec(),
        })
    }

    /// Borrow the challenge payload.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// A nonce that satisfies the PoW target for a challenge and difficulty.
///
/// # Examples
///
/// ```
/// use sovereign_crypto::pow::{PowChallenge, PowSolution};
///
/// let challenge = PowChallenge::new(b"demo-challenge").unwrap();
/// let solution = PowSolution::solve(&challenge, 100).unwrap();
/// assert!(solution.verify(&challenge, 100));
/// ```
///
/// # Errors
///
/// [`PowSolution::solve`] returns [`CryptoError::InvalidParameter`] when difficulty is
/// outside `100..=50000`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowSolution {
    nonce: u64,
}

impl PowSolution {
    /// Nonce that was found (little-endian encoded into the hash preimage).
    pub fn nonce(&self) -> u64 {
        self.nonce
    }

    /// Wrap a previously solved nonce for verification on the receive path.
    pub fn from_nonce(nonce: u64) -> Self {
        Self { nonce }
    }

    /// Search for a nonce meeting the difficulty target.
    pub fn solve(challenge: &PowChallenge, difficulty: u32) -> Result<Self, CryptoError> {
        validate_difficulty(difficulty)?;
        let mut nonce = 0u64;
        loop {
            if meets_target(challenge.as_bytes(), nonce, difficulty) {
                return Ok(Self { nonce });
            }
            nonce = nonce.wrapping_add(1);
        }
    }

    /// Verify this solution against a challenge and difficulty.
    pub fn verify(&self, challenge: &PowChallenge, difficulty: u32) -> bool {
        if validate_difficulty(difficulty).is_err() {
            return false;
        }
        meets_target(challenge.as_bytes(), self.nonce, difficulty)
    }
}

/// Compute clamped PoW difficulty from Phase 1 factors.
///
/// `final = clamp(BASE * reputation * trust / device_factor)` where
/// `device_factor = device_benchmark / reference_benchmark`.
///
/// # Errors
///
/// Returns [`CryptoError::InvalidParameter`] if any input is non-finite, non-positive,
/// or would not yield a finite difficulty before clamping.
pub fn calculate_pow_difficulty(
    device_benchmark: f64,
    reference_benchmark: f64,
    reputation_factor: f64,
    trust_factor: f64,
) -> Result<u32, CryptoError> {
    for v in [
        device_benchmark,
        reference_benchmark,
        reputation_factor,
        trust_factor,
    ] {
        if !v.is_finite() || v <= 0.0 {
            return Err(CryptoError::InvalidParameter);
        }
    }
    let device_factor = device_benchmark / reference_benchmark;
    if !device_factor.is_finite() || device_factor <= 0.0 {
        return Err(CryptoError::InvalidParameter);
    }
    let raw = f64::from(BASE_DIFFICULTY) * reputation_factor * trust_factor / device_factor;
    if !raw.is_finite() {
        return Err(CryptoError::InvalidParameter);
    }
    let rounded = raw.round();
    let clamped = rounded.clamp(f64::from(MIN_DIFFICULTY), f64::from(MAX_DIFFICULTY));
    Ok(clamped as u32)
}

/// Rough SHA-256 hashes-per-second benchmark for the current device.
///
/// Runs for about `duration` (minimum 10ms) counting digests over a fixed buffer.
pub fn benchmark_hashes_per_sec(duration: Duration) -> u64 {
    let duration = duration.max(Duration::from_millis(10));
    let payload = [0u8; 64];
    let start = Instant::now();
    let mut count = 0u64;
    while start.elapsed() < duration {
        let _ = Sha256::digest(payload);
        count = count.saturating_add(1);
    }
    let secs = start.elapsed().as_secs_f64().max(1e-6);
    ((count as f64) / secs).round().max(1.0) as u64
}

fn validate_difficulty(difficulty: u32) -> Result<(), CryptoError> {
    if !(MIN_DIFFICULTY..=MAX_DIFFICULTY).contains(&difficulty) {
        return Err(CryptoError::InvalidParameter);
    }
    Ok(())
}

/// Accept when the first 8 digest bytes (BE `u64`) are strictly below `u64::MAX / difficulty`.
fn meets_target(challenge: &[u8], nonce: u64, difficulty: u32) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(challenge);
    hasher.update(nonce.to_le_bytes());
    let digest = hasher.finalize();
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    let value = u64::from_be_bytes(head);
    let threshold = u64::MAX / u64::from(difficulty);
    value < threshold
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulty_clamps_to_bounds() {
        // Fast device → lower difficulty, but not below 100.
        let low = calculate_pow_difficulty(10_000_000.0, 1_000_000.0, 0.5, 0.1).unwrap();
        assert_eq!(low, MIN_DIFFICULTY);

        // Slow device + harsh reputation → hits max.
        let high = calculate_pow_difficulty(100_000.0, 1_000_000.0, 5.0, 1.0).unwrap();
        assert_eq!(high, MAX_DIFFICULTY);

        let mid = calculate_pow_difficulty(1_000_000.0, 1_000_000.0, 1.0, 1.0).unwrap();
        assert_eq!(mid, BASE_DIFFICULTY);
        assert!((MIN_DIFFICULTY..=MAX_DIFFICULTY).contains(&mid));
    }

    #[test]
    fn difficulty_rejects_bad_inputs() {
        assert!(matches!(
            calculate_pow_difficulty(0.0, 1.0, 1.0, 1.0),
            Err(CryptoError::InvalidParameter)
        ));
        assert!(matches!(
            calculate_pow_difficulty(1.0, 1.0, f64::NAN, 1.0),
            Err(CryptoError::InvalidParameter)
        ));
        // device_factor overflows to +inf
        assert!(matches!(
            calculate_pow_difficulty(f64::MAX, f64::MIN_POSITIVE, 1.0, 1.0),
            Err(CryptoError::InvalidParameter)
        ));
        // raw difficulty overflows to +inf (tiny device_factor)
        assert!(matches!(
            calculate_pow_difficulty(f64::MIN_POSITIVE, 1.0, 5.0, 1.0),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn solution_exposes_nonce() {
        let challenge = PowChallenge::new(b"nonce-api").unwrap();
        let solution = PowSolution::solve(&challenge, MIN_DIFFICULTY).unwrap();
        assert!(solution.verify(&challenge, MIN_DIFFICULTY));
        let wrapped = PowSolution::from_nonce(solution.nonce());
        assert!(wrapped.verify(&challenge, MIN_DIFFICULTY));
        assert_eq!(wrapped.nonce(), solution.nonce());
    }

    #[test]
    fn challenge_rejects_empty() {
        assert!(matches!(
            PowChallenge::new(b""),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn solve_verify_round_trip_low_difficulty() {
        let challenge = PowChallenge::new(b"unit-test-challenge").unwrap();
        let solution = PowSolution::solve(&challenge, MIN_DIFFICULTY).unwrap();
        assert!(solution.verify(&challenge, MIN_DIFFICULTY));
        assert!(!solution.verify(&challenge, 99)); // out of range → fail closed
        let other = PowChallenge::new(b"other-challenge").unwrap();
        assert!(!solution.verify(&other, MIN_DIFFICULTY));
    }

    #[test]
    fn solve_rejects_out_of_range_difficulty() {
        let challenge = PowChallenge::new(b"x").unwrap();
        assert!(matches!(
            PowSolution::solve(&challenge, 99),
            Err(CryptoError::InvalidParameter)
        ));
        assert!(matches!(
            PowSolution::solve(&challenge, 50_001),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn benchmark_is_positive() {
        let rate = benchmark_hashes_per_sec(Duration::from_millis(20));
        assert!(rate >= 1);
    }
}
