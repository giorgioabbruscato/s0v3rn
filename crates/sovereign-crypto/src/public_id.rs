//! `Sov_` + Base58Check public identity encoding.

use crate::CryptoError;

const PREFIX: &str = "Sov_";
const MIN_LEN: usize = 45;
const MAX_LEN: usize = 55;

/// Encode an Ed25519 verifying key as a SovereignChat public ID.
pub(crate) fn encode_public_id(verifying_key: &[u8; 32]) -> Result<String, CryptoError> {
    let body = bs58::encode(verifying_key).with_check().into_string();
    let public_id = format!("{PREFIX}{body}");
    validate_public_id(&public_id)?;
    Ok(public_id)
}

/// Decode the Ed25519 verifying key embedded in a SovereignChat public ID.
///
/// # Errors
///
/// Returns [`CryptoError::PublicIdInvariant`] when the prefix, checksum, or
/// payload length is invalid.
///
/// # Security
///
/// This operates on public data only; never pass secrets into this function.
///
/// # Examples
///
/// ```
/// use sovereign_crypto::{verifying_key_from_public_id, Identity};
///
/// let identity = Identity::generate().expect("osrng");
/// let key = verifying_key_from_public_id(identity.public_id()).expect("decode");
/// assert_eq!(key, identity.verifying_key_bytes());
/// ```
pub fn verifying_key_from_public_id(public_id: &str) -> Result<[u8; 32], CryptoError> {
    decode_payload(public_id)
}

fn decode_payload(public_id: &str) -> Result<[u8; 32], CryptoError> {
    let body = public_id
        .strip_prefix(PREFIX)
        .ok_or(CryptoError::PublicIdInvariant)?;
    let bytes = bs58::decode(body)
        .with_check(None)
        .into_vec()
        .map_err(|_| CryptoError::PublicIdInvariant)?;
    <[u8; 32]>::try_from(bytes.as_slice()).map_err(|_| CryptoError::PublicIdInvariant)
}

fn validate_public_id(public_id: &str) -> Result<(), CryptoError> {
    if !public_id.starts_with(PREFIX) {
        return Err(CryptoError::PublicIdInvariant);
    }
    let len = public_id.len();
    if !(MIN_LEN..=MAX_LEN).contains(&len) {
        return Err(CryptoError::PublicIdInvariant);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_round_trip() {
        let key = [3u8; 32];
        let id = encode_public_id(&key).expect("encode");
        assert!(id.starts_with("Sov_"));
        assert_eq!(decode_payload(&id).expect("decode"), key);
    }

    #[test]
    fn validate_rejects_missing_prefix() {
        assert!(validate_public_id("xxx_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_err());
    }

    #[test]
    fn validate_rejects_short_id() {
        assert!(validate_public_id("Sov_short").is_err());
    }

    #[test]
    fn validate_rejects_long_id() {
        let long = format!("Sov_{}", "a".repeat(60));
        assert!(validate_public_id(&long).is_err());
    }

    #[test]
    fn decode_rejects_missing_prefix() {
        assert!(decode_payload("not_a_sov_id").is_err());
    }

    #[test]
    fn decode_rejects_bad_checksum() {
        assert!(decode_payload("Sov_11111111111111111111111111111111").is_err());
    }

    #[test]
    fn decode_rejects_wrong_payload_length() {
        // Valid Base58Check of a 1-byte payload → length mismatch vs 32.
        let body = bs58::encode([0u8; 1]).with_check().into_string();
        let id = format!("Sov_{body}");
        // May fail length validate first if too short; force via decode_payload
        // after constructing a long-enough fake by only testing decode path
        // when prefix is present: use encode of 31 bytes manually.
        let body31 = bs58::encode([1u8; 31]).with_check().into_string();
        let id31 = format!("Sov_{body31}");
        if id31.len() >= MIN_LEN && id31.len() <= MAX_LEN {
            assert!(decode_payload(&id31).is_err());
        } else {
            assert!(validate_public_id(&id31).is_err());
            let _ = id;
        }
    }
}
