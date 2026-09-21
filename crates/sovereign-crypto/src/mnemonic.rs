//! BIP-39 mnemonic encoding of master entropy.

use bip39::Mnemonic;

use crate::CryptoError;

/// Supported BIP-39 mnemonic strengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MnemonicLength {
    /// 128-bit entropy → 12 words.
    Words12,
    /// 256-bit entropy → 24 words.
    Words24,
}

impl MnemonicLength {
    /// Entropy size in bytes for this mnemonic length.
    pub fn entropy_bytes(self) -> usize {
        match self {
            Self::Words12 => 16,
            Self::Words24 => 32,
        }
    }
}

pub(crate) fn entropy_to_mnemonic(entropy: &[u8]) -> Result<String, CryptoError> {
    let mnemonic = Mnemonic::from_entropy(entropy).map_err(|_| CryptoError::InvalidMnemonic)?;
    Ok(mnemonic.to_string())
}

pub(crate) fn mnemonic_to_entropy(phrase: &str) -> Result<Vec<u8>, CryptoError> {
    let mnemonic = Mnemonic::parse_normalized(phrase).map_err(|_| CryptoError::InvalidMnemonic)?;
    Ok(mnemonic.to_entropy())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Identity;

    #[test]
    fn words24_round_trip() {
        let identity = Identity::generate_with_length(MnemonicLength::Words24).expect("gen");
        let phrase = identity.to_mnemonic(MnemonicLength::Words24).expect("out");
        assert_eq!(phrase.split_whitespace().count(), 24);
        let restored = Identity::from_mnemonic(&phrase).expect("in");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn words12_round_trip() {
        let identity = Identity::generate_with_length(MnemonicLength::Words12).expect("gen");
        let phrase = identity.to_mnemonic(MnemonicLength::Words12).expect("out");
        assert_eq!(phrase.split_whitespace().count(), 12);
        let restored = Identity::from_mnemonic(&phrase).expect("in");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn invalid_mnemonic_rejected() {
        assert_eq!(
            mnemonic_to_entropy("not a real bip39 phrase at all forever").unwrap_err(),
            CryptoError::InvalidMnemonic
        );
    }

    #[test]
    fn length_mismatch_rejected() {
        let identity = Identity::generate_with_length(MnemonicLength::Words24).expect("gen");
        assert_eq!(
            identity.to_mnemonic(MnemonicLength::Words12).unwrap_err(),
            CryptoError::InvalidParameter
        );
    }
}
