//! Stranger message send path with rate limiting and proof-of-work.

use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use sovereign_crypto::antispam::{RateLimitDecision, StrangerRateLimiter};
use sovereign_crypto::pow::{calculate_pow_difficulty, PowChallenge, PowSolution};
use sovereign_crypto::CryptoError;

use crate::ProtocolError;

/// Inputs for a stranger send attempt.
#[derive(Clone, Debug)]
pub struct SendRequest {
    /// Opaque peer identifier (public id digest, never phone/email).
    pub peer_id: Vec<u8>,
    /// Message payload bytes (already application-framed; not necessarily sealed).
    pub payload: Vec<u8>,
    /// Device hash-rate benchmark (hashes/sec).
    pub device_benchmark: f64,
    /// Reference device hash-rate.
    pub reference_benchmark: f64,
    /// Reputation factor (see Phase 1 / FEAT-009).
    pub reputation_factor: f64,
    /// Trust factor toward recipient.
    pub trust_factor: f64,
}

/// Envelope carrying PoW proof for an outbound stranger message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowProtectedEnvelope {
    /// Opaque peer id echoed for the network layer.
    pub peer_id: Vec<u8>,
    /// Original payload (sealing happens in later protocol FEATs).
    pub payload: Vec<u8>,
    /// Challenge bytes bound to payload+peer.
    pub challenge: Vec<u8>,
    /// Difficulty used for the proof.
    pub difficulty: u32,
    /// Solved nonce.
    pub nonce: u64,
}

impl PowProtectedEnvelope {
    /// Verify the attached PoW solution.
    pub fn verify_pow(&self) -> bool {
        let Ok(challenge) = PowChallenge::new(&self.challenge) else {
            return false;
        };
        PowSolution::from_nonce(self.nonce).verify(&challenge, self.difficulty)
    }
}

/// Result of preparing a stranger send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendResult {
    /// PoW-protected envelope.
    pub envelope: PowProtectedEnvelope,
    /// Rate-limit decision (caller should honor `delay`).
    pub rate_limit: RateLimitDecision,
}

/// Client-side stranger send helper (in-memory rate limiter).
///
/// # Examples
///
/// ```
/// use std::time::Instant;
/// use sovereign_protocol::send::{MessageSender, SendRequest};
///
/// let mut sender = MessageSender::new();
/// let req = SendRequest {
///     peer_id: b"peer-opaque".to_vec(),
///     payload: b"hello".to_vec(),
///     device_benchmark: 1_000_000.0,
///     reference_benchmark: 1_000_000.0,
///     reputation_factor: 1.0,
///     trust_factor: 1.0,
/// };
/// let result = sender
///     .prepare_stranger_send_with_difficulty(&req, Instant::now(), 100)
///     .expect("send");
/// assert!(result.envelope.verify_pow());
/// ```
///
/// # Security
///
/// Do not log payloads. Peer IDs must remain opaque.
#[derive(Debug, Default)]
pub struct MessageSender {
    limiter: StrangerRateLimiter,
}

impl MessageSender {
    /// Empty sender with a fresh rate limiter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Prepare a stranger send using Phase 1 difficulty calibration.
    pub fn prepare_stranger_send(
        &mut self,
        request: &SendRequest,
        now: Instant,
    ) -> Result<SendResult, ProtocolError> {
        let difficulty = calculate_pow_difficulty(
            request.device_benchmark,
            request.reference_benchmark,
            request.reputation_factor,
            request.trust_factor,
        )
        .map_err(map_crypto)?;
        self.prepare_stranger_send_with_difficulty(request, now, difficulty)
    }

    /// Prepare a stranger send with an explicit difficulty (tests / overrides).
    pub fn prepare_stranger_send_with_difficulty(
        &mut self,
        request: &SendRequest,
        now: Instant,
        difficulty: u32,
    ) -> Result<SendResult, ProtocolError> {
        if request.peer_id.is_empty() || request.payload.is_empty() {
            return Err(ProtocolError::InvalidParameter);
        }
        let rate_limit = self
            .limiter
            .record_send(&request.peer_id, now)
            .map_err(map_crypto)?;

        let challenge_bytes = challenge_for(&request.peer_id, &request.payload);
        let challenge = PowChallenge::new(&challenge_bytes).map_err(map_crypto)?;
        let solution = PowSolution::solve(&challenge, difficulty).map_err(map_crypto)?;

        Ok(SendResult {
            envelope: PowProtectedEnvelope {
                peer_id: request.peer_id.clone(),
                payload: request.payload.clone(),
                challenge: challenge_bytes,
                difficulty,
                nonce: solution.nonce(),
            },
            rate_limit,
        })
    }
}

/// Build PoW challenge bytes: SHA-256(peer_id || payload).
pub fn challenge_for(peer_id: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(peer_id);
    hasher.update(payload);
    hasher.finalize().to_vec()
}

/// Suggested sleep before transmitting (from rate limiter).
pub fn suggested_delay(result: &SendResult) -> Duration {
    result.rate_limit.delay()
}

fn map_crypto(err: CryptoError) -> ProtocolError {
    match err {
        CryptoError::InvalidParameter => ProtocolError::InvalidParameter,
        _ => ProtocolError::CryptoFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sovereign_crypto::pow::MIN_DIFFICULTY;

    fn sample_request() -> SendRequest {
        SendRequest {
            peer_id: b"opaque-peer".to_vec(),
            payload: b"ciphertext-or-frame".to_vec(),
            device_benchmark: 1_000_000.0,
            reference_benchmark: 1_000_000.0,
            reputation_factor: 1.0,
            trust_factor: 1.0,
        }
    }

    #[test]
    fn prepare_send_attaches_verifiable_pow() {
        let mut sender = MessageSender::new();
        let result = sender
            .prepare_stranger_send_with_difficulty(&sample_request(), Instant::now(), MIN_DIFFICULTY)
            .unwrap();
        assert!(result.envelope.verify_pow());
        assert_eq!(result.rate_limit.count(), 1);
        assert!(suggested_delay(&result).is_zero());
    }

    #[test]
    fn rejects_empty_peer_or_payload() {
        let mut sender = MessageSender::new();
        let mut bad = sample_request();
        bad.peer_id.clear();
        assert_eq!(
            sender.prepare_stranger_send_with_difficulty(&bad, Instant::now(), MIN_DIFFICULTY),
            Err(ProtocolError::InvalidParameter)
        );
        let mut bad2 = sample_request();
        bad2.payload.clear();
        assert_eq!(
            sender.prepare_stranger_send_with_difficulty(&bad2, Instant::now(), MIN_DIFFICULTY),
            Err(ProtocolError::InvalidParameter)
        );
    }

    #[test]
    fn rate_limit_delay_after_soft_limit() {
        let mut sender = MessageSender::new();
        let req = sample_request();
        let start = Instant::now();
        for i in 0..50 {
            let r = sender
                .prepare_stranger_send_with_difficulty(
                    &req,
                    start + Duration::from_millis(i),
                    MIN_DIFFICULTY,
                )
                .unwrap();
            assert!(r.rate_limit.delay().is_zero());
        }
        let last = sender
            .prepare_stranger_send_with_difficulty(
                &req,
                start + Duration::from_millis(60),
                MIN_DIFFICULTY,
            )
            .unwrap();
        assert!(last.rate_limit.count() > 50);
        assert!(!last.rate_limit.delay().is_zero());
    }

    #[test]
    fn calibrated_difficulty_send_works() {
        let mut sender = MessageSender::new();
        let mut req = sample_request();
        req.device_benchmark = 10_000_000.0;
        req.reputation_factor = 0.5;
        req.trust_factor = 0.1;
        let result = sender.prepare_stranger_send(&req, Instant::now()).unwrap();
        assert_eq!(result.envelope.difficulty, MIN_DIFFICULTY);
        assert!(result.envelope.verify_pow());
    }
}
