//! Pairwise safety numbers (emoji fingerprint + digit checksum).

use std::sync::OnceLock;

use hmac::{Hmac, Mac};
use sha2::Sha512;

use crate::CryptoError;

type HmacSha512 = Hmac<Sha512>;

/// Domain-separation HMAC key (Phase 1 §1.3 / Sprint 2 Task 2.1).
const HMAC_KEY: &[u8] = b"SovereignChat_v3";

const EMOJI_COUNT: usize = 6;
const DICT_SIZE: usize = 2048;
const KEY_LEN: usize = 32;

/// Human-comparable pairwise safety number for two verifying keys.
///
/// # Examples
///
/// ```
/// use sovereign_crypto::{Identity, SafetyNumber};
///
/// let alice = Identity::generate().expect("osrng");
/// let bob = Identity::generate().expect("osrng");
/// let a = alice.verifying_key_bytes();
/// let b = bob.verifying_key_bytes();
/// let safety = SafetyNumber::generate(&a, &b).expect("keys");
/// assert_eq!(safety.emoji().len(), 6);
/// assert_eq!(safety.digits().len(), 4);
/// assert_eq!(
///     SafetyNumber::generate(&a, &b).unwrap(),
///     SafetyNumber::generate(&b, &a).unwrap()
/// );
/// ```
///
/// # Errors
///
/// Returns [`CryptoError::InvalidParameter`] when either key is not 32 bytes.
///
/// # Security
///
/// Accepts public verifying keys only. Never pass private key material.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafetyNumber {
    emoji: [String; EMOJI_COUNT],
    digits: String,
}

impl SafetyNumber {
    /// Compute the safety number for two Ed25519 verifying keys (order-independent).
    pub fn generate(public_key_a: &[u8], public_key_b: &[u8]) -> Result<Self, CryptoError> {
        if public_key_a.len() != KEY_LEN || public_key_b.len() != KEY_LEN {
            return Err(CryptoError::InvalidParameter);
        }

        let (lo, hi) = if public_key_a <= public_key_b {
            (public_key_a, public_key_b)
        } else {
            (public_key_b, public_key_a)
        };

        // `HMAC_KEY` is a non-empty compile-time constant; `new_from_slice` only fails on empty keys.
        let mut mac = HmacSha512::new_from_slice(HMAC_KEY).expect("non-empty HMAC key");
        mac.update(lo);
        mac.update(hi);
        let digest = mac.finalize().into_bytes();

        let dict = dictionary();
        let mut emoji: [String; EMOJI_COUNT] = std::array::from_fn(|_| String::new());
        for (i, slot) in emoji.iter_mut().enumerate() {
            let bit_offset = i * 11;
            let idx = read_11_bits(&digest, bit_offset) as usize % DICT_SIZE;
            *slot = dict[idx].to_string();
        }

        // Bytes covering bits 66.. follow: use digest[9..13] for a u32 checksum space.
        let checksum = u32::from_be_bytes([digest[9], digest[10], digest[11], digest[12]]) % 10_000;
        let digits = format!("{checksum:04}");

        Ok(Self { emoji, digits })
    }

    /// Six dictionary emoji (Unicode strings), left-to-right display order.
    pub fn emoji(&self) -> &[String; EMOJI_COUNT] {
        &self.emoji
    }

    /// Four-digit ASCII checksum (`0000`–`9999`).
    pub fn digits(&self) -> &str {
        &self.digits
    }

    /// Compact display form: emoji concatenated with a space then digits.
    pub fn display(&self) -> String {
        format!("{} {}", self.emoji.join(""), self.digits)
    }
}

fn dictionary() -> &'static [&'static str] {
    static DICT: OnceLock<Vec<&'static str>> = OnceLock::new();
    DICT.get_or_init(|| {
        let raw = include_str!("emoji_dictionary.txt");
        let entries: Vec<&'static str> = raw.lines().filter(|l| !l.is_empty()).collect();
        debug_assert_eq!(entries.len(), DICT_SIZE);
        entries
    })
    .as_slice()
}

/// Read 11 bits starting at `bit_offset` from a big-endian bit stream over `bytes`.
fn read_11_bits(bytes: &[u8], bit_offset: usize) -> u16 {
    let mut value: u16 = 0;
    for i in 0..11 {
        let bit_index = bit_offset + i;
        let byte = bytes[bit_index / 8];
        let bit = (byte >> (7 - (bit_index % 8))) & 1;
        value = (value << 1) | u16::from(bit);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Identity;

    fn two_keys() -> ([u8; 32], [u8; 32]) {
        let a = Identity::generate().expect("a");
        let b = Identity::generate().expect("b");
        (a.verifying_key_bytes(), b.verifying_key_bytes())
    }

    #[test]
    fn dictionary_has_2048_unique_entries() {
        let dict = dictionary();
        assert_eq!(dict.len(), 2048);
        let mut set = std::collections::HashSet::new();
        for e in dict {
            assert!(set.insert(*e), "duplicate emoji in dictionary");
        }
    }

    #[test]
    fn generate_is_deterministic_and_order_independent() {
        let (a, b) = two_keys();
        let s1 = SafetyNumber::generate(&a, &b).unwrap();
        let s2 = SafetyNumber::generate(&a, &b).unwrap();
        let s3 = SafetyNumber::generate(&b, &a).unwrap();
        assert_eq!(s1, s2);
        assert_eq!(s1, s3);
        assert_eq!(s1.emoji().len(), 6);
        assert_eq!(s1.digits().len(), 4);
        assert!(s1.digits().chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn rejects_wrong_key_lengths() {
        let (a, _) = two_keys();
        assert!(matches!(
            SafetyNumber::generate(&a, &a[..16]),
            Err(CryptoError::InvalidParameter)
        ));
        assert!(matches!(
            SafetyNumber::generate(&[], &a),
            Err(CryptoError::InvalidParameter)
        ));
    }

    #[test]
    fn different_pairs_usually_differ() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..32 {
            let (a, b) = two_keys();
            let s = SafetyNumber::generate(&a, &b).unwrap();
            seen.insert(s.display());
        }
        assert!(seen.len() >= 30, "unexpected collisions among random pairs");
    }

    #[test]
    fn self_pair_is_allowed() {
        let (a, _) = two_keys();
        let s = SafetyNumber::generate(&a, &a).unwrap();
        assert_eq!(s.emoji().len(), 6);
        assert_eq!(s.digits().len(), 4);
    }
}
