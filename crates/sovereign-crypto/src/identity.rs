//! Local cryptographic identity (Ed25519 + X25519 from HKDF master entropy).

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::guardian::{open_share, seal_share_for_guardian, SealedGuardianShare};
use crate::master::{
    derive_ed25519_seed, derive_x25519_seed, fill_csprng, MasterKey, PinKdfParams, PinSalt,
};
use crate::mnemonic::{self, MnemonicLength};
use crate::public_id::encode_public_id;
use crate::seal::{self, SealedIdentity};
use crate::shamir::{self, RecoveryShare};
use crate::CryptoError;

/// A SovereignChat user identity: master entropy, signing key, key-exchange key, and public ID.
///
/// # Examples
///
/// ```
/// use sovereign_crypto::Identity;
///
/// let identity = Identity::generate().expect("osrng");
/// assert!(identity.public_id().starts_with("Sov_"));
/// assert!((45..=55).contains(&identity.public_id().len()));
/// ```
///
/// # Errors
///
/// Generation and recovery APIs return [`CryptoError`] variants without embedding secrets.
///
/// # Security
///
/// Private keys and master entropy are zeroized on drop. Never log an `Identity`.
#[derive(ZeroizeOnDrop)]
pub struct Identity {
    #[zeroize(skip)]
    public_id: String,
    master: Vec<u8>,
    signing_key: SigningKey,
    x25519_secret: StaticSecret,
    #[zeroize(skip)]
    x25519_public: X25519PublicKey,
}

impl Identity {
    /// Generate a new identity (256-bit master entropy → 24-word mnemonic strength).
    pub fn generate() -> Result<Self, CryptoError> {
        Self::generate_with_length(MnemonicLength::Words24)
    }

    /// Generate with 128-bit (12-word) or 256-bit (24-word) master entropy.
    pub fn generate_with_length(length: MnemonicLength) -> Result<Self, CryptoError> {
        let mut master = vec![0u8; length.entropy_bytes()];
        fill_csprng(&mut master)?;
        let identity = Self::from_master_entropy(&master)?;
        master.zeroize();
        Ok(identity)
    }

    /// Build an identity from BIP-39 master entropy (16 or 32 bytes).
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::InvalidParameter`] for unsupported lengths.
    pub fn from_master_entropy(master: &[u8]) -> Result<Self, CryptoError> {
        if master.len() != 16 && master.len() != 32 {
            return Err(CryptoError::InvalidParameter);
        }
        let ed_seed = derive_ed25519_seed(master)?;
        let mut x_seed = derive_x25519_seed(master)?;
        let signing_key = SigningKey::from_bytes(&ed_seed);
        let x25519_secret = StaticSecret::from(x_seed);
        x_seed.zeroize();
        let x25519_public = X25519PublicKey::from(&x25519_secret);
        let verifying_bytes = signing_key.verifying_key().to_bytes();
        let public_id = encode_public_id(&verifying_bytes)?;
        Ok(Self {
            public_id,
            master: master.to_vec(),
            signing_key,
            x25519_secret,
            x25519_public,
        })
    }

    /// Public identifier (`Sov_` + Base58Check of the Ed25519 verifying key).
    pub fn public_id(&self) -> &str {
        &self.public_id
    }

    /// Ed25519 verifying key bytes (32 bytes).
    pub fn verifying_key_bytes(&self) -> [u8; 32] {
        self.signing_key.verifying_key().to_bytes()
    }

    /// X25519 public key for key exchange.
    pub fn x25519_public(&self) -> &X25519PublicKey {
        &self.x25519_public
    }

    /// X25519 static secret for this identity (guardian share open / ECDH).
    ///
    /// # Security
    ///
    /// Secret key material—never log or serialize outside OS-protected storage.
    pub fn x25519_secret(&self) -> &StaticSecret {
        &self.x25519_secret
    }

    /// Sign `message` with the identity Ed25519 key (e.g. signed pre-keys).
    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.signing_key.sign(message).to_bytes()
    }

    /// Verify an Ed25519 signature over `message` for this identity's verifying key.
    pub fn verify(&self, message: &[u8], signature: &[u8; 64]) -> Result<(), CryptoError> {
        Self::verify_with_verifying_key(&self.verifying_key_bytes(), message, signature)
    }

    /// Verify using raw verifying-key bytes (peer identity key).
    pub fn verify_with_verifying_key(
        verifying_key: &[u8; 32],
        message: &[u8],
        signature: &[u8; 64],
    ) -> Result<(), CryptoError> {
        let vk = VerifyingKey::from_bytes(verifying_key).map_err(|_| CryptoError::InvalidParameter)?;
        let sig = Signature::from_bytes(signature);
        vk.verify(message, &sig)
            .map_err(|_| CryptoError::SignatureFailed)
    }

    /// Export a BIP-39 mnemonic matching this identity's master entropy length.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::InvalidMnemonic`] if entropy cannot be encoded.
    ///
    /// # Security
    ///
    /// The mnemonic is equivalent to the private key—never log it.
    pub fn to_mnemonic(&self, length: MnemonicLength) -> Result<String, CryptoError> {
        if self.master.len() != length.entropy_bytes() {
            return Err(CryptoError::InvalidParameter);
        }
        mnemonic::entropy_to_mnemonic(&self.master)
    }

    /// Restore an identity from a BIP-39 mnemonic (checksum validated).
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::InvalidMnemonic`] on checksum or word-list failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use sovereign_crypto::{Identity, MnemonicLength};
    ///
    /// let identity = Identity::generate().expect("gen");
    /// let phrase = identity.to_mnemonic(MnemonicLength::Words24).expect("mnemonic");
    /// let restored = Identity::from_mnemonic(&phrase).expect("restore");
    /// assert_eq!(identity.public_id(), restored.public_id());
    /// ```
    pub fn from_mnemonic(phrase: &str) -> Result<Self, CryptoError> {
        let entropy = mnemonic::mnemonic_to_entropy(phrase)?;
        Self::from_master_entropy(&entropy)
    }

    /// Seal master entropy under a PIN-derived master key (embeds a fresh PIN salt).
    ///
    /// # Errors
    ///
    /// Returns AEAD/KDF/RNG errors from seal construction.
    pub fn seal_with_pin(&self, pin: &str) -> Result<SealedIdentity, CryptoError> {
        let salt = PinSalt::generate()?;
        let key = MasterKey::derive_from_pin(pin, &salt)?;
        seal::seal_master(&self.master, &key, salt)
    }

    /// Seal using an existing master key and salt (caller manages PIN derivation).
    pub fn seal(&self, key: &MasterKey, salt: PinSalt) -> Result<SealedIdentity, CryptoError> {
        seal::seal_master(&self.master, key, salt)
    }

    /// Open a sealed identity with the correct master key.
    pub fn unseal(sealed: &SealedIdentity, key: &MasterKey) -> Result<Self, CryptoError> {
        let master = seal::unseal_master(sealed, key)?;
        Self::from_master_entropy(&master)
    }

    /// Open a sealed identity by re-deriving the master key from PIN + embedded salt.
    ///
    /// Argon2id params are selected from the seal version byte (TASK-100):
    /// v1 legacy (19 MiB/t=2) or v2 current (32 MiB/t=3).
    pub fn unseal_with_pin(sealed: &SealedIdentity, pin: &str) -> Result<Self, CryptoError> {
        let params = PinKdfParams::for_seal_version(sealed.version())?;
        let key = MasterKey::derive_from_pin_with_params(pin, sealed.pin_salt(), &params)?;
        Self::unseal(sealed, &key)
    }

    /// Split master entropy into `n` Shamir shares with threshold `k`.
    ///
    /// Defaults for Sprint 1: `n = 5`, `k = 3`.
    pub fn split_shares(&self, n: u8, k: u8) -> Result<Vec<RecoveryShare>, CryptoError> {
        shamir::split(&self.master, n, k)
    }

    /// Combine Shamir shares back into an identity.
    pub fn combine_shares(shares: &[RecoveryShare], k: u8) -> Result<Self, CryptoError> {
        let master = shamir::combine(shares, k)?;
        Self::from_master_entropy(&master)
    }

    /// Seal one recovery share to a guardian's X25519 public key.
    pub fn seal_share(
        share: &RecoveryShare,
        guardian_pk: &X25519PublicKey,
    ) -> Result<SealedGuardianShare, CryptoError> {
        seal_share_for_guardian(share, guardian_pk)
    }

    /// Open a guardian-sealed share with the guardian's X25519 secret.
    pub fn open_share(
        sealed: &SealedGuardianShare,
        guardian_sk: &StaticSecret,
    ) -> Result<RecoveryShare, CryptoError> {
        open_share(sealed, guardian_sk)
    }
}

/// Maps a `getrandom` failure into [`CryptoError::RNGUnavailable`].
pub(crate) fn map_getrandom_error(_err: getrandom::Error) -> CryptoError {
    CryptoError::RNGUnavailable
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("public_id", &self.public_id)
            .field("master", &"[redacted]")
            .field("signing_key", &"[redacted]")
            .field("x25519_secret", &"[redacted]")
            .field("x25519_public", &self.x25519_public)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verifying_key_from_public_id;
    use crate::{MasterKey, PinSalt};
    use std::collections::HashSet;

    #[test]
    fn sign_and_verify_round_trip() {
        let identity = Identity::generate().expect("generate");
        let sig = identity.sign(b"prekey");
        identity.verify(b"prekey", &sig).unwrap();
        assert!(identity.verify(b"other", &sig).is_err());
    }

    #[test]
    fn generate_public_id_has_sov_prefix() {
        let identity = Identity::generate().expect("generate");
        assert!(identity.public_id().starts_with("Sov_"));
    }

    #[test]
    fn generate_public_id_length_in_bounds() {
        let identity = Identity::generate().expect("generate");
        let len = identity.public_id().len();
        assert!((45..=55).contains(&len), "len {len}");
    }

    #[test]
    fn generate_ids_are_unique() {
        let mut seen = HashSet::new();
        for _ in 0..32 {
            let id = Identity::generate().expect("generate").public_id().to_string();
            assert!(seen.insert(id));
        }
    }

    #[test]
    fn public_id_payload_matches_verifying_key() {
        let identity = Identity::generate().expect("generate");
        let decoded = verifying_key_from_public_id(identity.public_id()).expect("decode");
        assert_eq!(decoded, identity.verifying_key_bytes());
    }

    #[test]
    fn from_master_is_deterministic() {
        let master = [7u8; 32];
        let a = Identity::from_master_entropy(&master).expect("a");
        let b = Identity::from_master_entropy(&master).expect("b");
        assert_eq!(a.public_id(), b.public_id());
        assert_eq!(a.x25519_public().as_bytes(), b.x25519_public().as_bytes());
    }

    #[test]
    fn from_master_rejects_bad_length() {
        assert_eq!(
            Identity::from_master_entropy(&[1u8; 8]).unwrap_err(),
            CryptoError::InvalidParameter
        );
    }

    #[test]
    fn debug_redacts_secrets() {
        let identity = Identity::generate().expect("generate");
        let rendered = format!("{identity:?}");
        assert!(rendered.contains("[redacted]"));
        assert!(rendered.contains(identity.public_id()));
    }

    #[test]
    fn map_getrandom_error_is_rng_unavailable() {
        let err = getrandom::Error::UNSUPPORTED;
        assert_eq!(map_getrandom_error(err), CryptoError::RNGUnavailable);
        assert_eq!(
            map_getrandom_error(err).to_string(),
            "secure random number generator unavailable"
        );
    }

    #[test]
    fn seal_unseal_with_pin_round_trip() {
        let identity = Identity::generate().expect("gen");
        let sealed = identity.seal_with_pin("correct-pin").expect("seal");
        let restored = Identity::unseal_with_pin(&sealed, "correct-pin").expect("unseal");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn seal_with_master_key_round_trip() {
        let identity = Identity::generate().expect("gen");
        let salt = PinSalt::generate().expect("salt");
        let key = MasterKey::derive_from_pin("pin", &salt).expect("key");
        let sealed = identity.seal(&key, salt).expect("seal");
        let restored = Identity::unseal(&sealed, &key).expect("unseal");
        assert_eq!(identity.public_id(), restored.public_id());
    }

    #[test]
    fn identity_share_seal_wrappers() {
        let identity = Identity::generate().expect("gen");
        let guardian = Identity::generate().expect("guardian");
        let shares = identity.split_shares(5, 3).expect("split");
        let sealed = Identity::seal_share(&shares[0], guardian.x25519_public()).expect("seal");
        assert_eq!(sealed.ephemeral_public().len(), 32);
        let opened = Identity::open_share(&sealed, guardian.x25519_secret()).expect("open");
        assert_eq!(opened.as_bytes(), shares[0].as_bytes());
    }
}
