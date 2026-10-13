//! Pre-key bundle generation and replenishment (Sprint 4 Task 4.1).

use rand::rngs::OsRng;
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroize;

use crate::identity::Identity;
use crate::CryptoError;

/// Default one-time pre-key pool size.
pub const DEFAULT_OPK_COUNT: usize = 100;
/// Default signed pre-key count.
pub const DEFAULT_SPK_COUNT: usize = 3;
/// Replenish OPKs when remaining below this threshold.
pub const OPK_REPLENISH_THRESHOLD: usize = 20;

/// A signed pre-key: X25519 public + Ed25519 signature over the public bytes.
#[derive(Clone, Debug)]
pub struct SignedPreKey {
    /// Pre-key id.
    pub id: u32,
    /// X25519 public key.
    pub public: [u8; 32],
    /// Ed25519 signature by identity key.
    pub signature: [u8; 64],
}

/// One-time pre-key public half.
#[derive(Clone, Debug)]
pub struct OneTimePreKey {
    /// Pre-key id.
    pub id: u32,
    /// X25519 public key.
    pub public: [u8; 32],
}

/// Published pre-key material for X3DH (public half only).
#[derive(Clone, Debug)]
pub struct PreKeyBundle {
    /// Identity Ed25519 verifying key.
    pub identity_key: [u8; 32],
    /// Identity X25519 public (IK for DH).
    pub identity_x25519: [u8; 32],
    /// Signed pre-keys.
    pub signed_pre_keys: Vec<SignedPreKey>,
    /// One-time pre-keys.
    pub one_time_keys: Vec<OneTimePreKey>,
}

/// Local secret state accompanying a published bundle.
pub struct PreKeySecrets {
    /// SPK secrets keyed by id.
    pub signed: Vec<(u32, StaticSecret)>,
    /// OPK secrets keyed by id.
    pub one_time: Vec<(u32, StaticSecret)>,
    next_spk_id: u32,
    next_opk_id: u32,
}

impl PreKeySecrets {
    /// Remaining one-time pre-keys.
    pub fn opk_remaining(&self) -> usize {
        self.one_time.len()
    }

    /// Take (consume) an OPK secret by id.
    pub fn take_opk(&mut self, id: u32) -> Option<StaticSecret> {
        if let Some(pos) = self.one_time.iter().position(|(i, _)| *i == id) {
            Some(self.one_time.remove(pos).1)
        } else {
            None
        }
    }

    /// Lookup SPK secret by id.
    pub fn spk(&self, id: u32) -> Option<&StaticSecret> {
        self.signed.iter().find(|(i, _)| *i == id).map(|(_, s)| s)
    }
}

impl PreKeyBundle {
    /// Generate a fresh pool: `opk_count` OPKs and `spk_count` signed SPKs.
    pub fn generate(
        identity: &Identity,
        opk_count: usize,
        spk_count: usize,
    ) -> Result<(Self, PreKeySecrets), CryptoError> {
        if opk_count == 0 || spk_count == 0 {
            return Err(CryptoError::InvalidParameter);
        }
        let mut secrets = PreKeySecrets {
            signed: Vec::new(),
            one_time: Vec::new(),
            next_spk_id: 1,
            next_opk_id: 1,
        };
        let mut signed_pre_keys = Vec::new();
        for _ in 0..spk_count {
            let id = secrets.next_spk_id;
            secrets.next_spk_id += 1;
            let sk = StaticSecret::random_from_rng(OsRng);
            let pk = PublicKey::from(&sk);
            let public = *pk.as_bytes();
            let signature = identity.sign(&public);
            secrets.signed.push((id, sk));
            signed_pre_keys.push(SignedPreKey {
                id,
                public,
                signature,
            });
        }
        let mut one_time_keys = Vec::new();
        for _ in 0..opk_count {
            let id = secrets.next_opk_id;
            secrets.next_opk_id += 1;
            let sk = StaticSecret::random_from_rng(OsRng);
            let pk = PublicKey::from(&sk);
            one_time_keys.push(OneTimePreKey {
                id,
                public: *pk.as_bytes(),
            });
            secrets.one_time.push((id, sk));
        }
        Ok((
            Self {
                identity_key: identity.verifying_key_bytes(),
                identity_x25519: *identity.x25519_public().as_bytes(),
                signed_pre_keys,
                one_time_keys,
            },
            secrets,
        ))
    }

    /// Replenish OPKs in-place when remaining &lt; [`OPK_REPLENISH_THRESHOLD`].
    pub fn replenish_opks(
        &mut self,
        secrets: &mut PreKeySecrets,
        target: usize,
    ) -> Result<(), CryptoError> {
        while secrets.opk_remaining() < target {
            let id = secrets.next_opk_id;
            secrets.next_opk_id += 1;
            let sk = StaticSecret::random_from_rng(OsRng);
            let pk = PublicKey::from(&sk);
            self.one_time_keys.push(OneTimePreKey {
                id,
                public: *pk.as_bytes(),
            });
            secrets.one_time.push((id, sk));
        }
        Ok(())
    }


    /// User-facing / audit message for a verification failure (no secret material).
    pub fn verification_failure_message(kind: &str) -> String {
        format!("pre-key verification failed: {kind}")
    }

    /// Verify all SPK signatures against the bundle identity key (Task 4.3).
    pub fn verify_signatures(&self) -> Result<(), CryptoError> {
        for spk in &self.signed_pre_keys {
            Identity::verify_with_verifying_key(&self.identity_key, &spk.public, &spk.signature)?;
        }
        Ok(())
    }
}

impl Drop for PreKeySecrets {
    fn drop(&mut self) {
        for (_, sk) in &mut self.signed {
            let mut bytes = sk.to_bytes();
            bytes.zeroize();
        }
        for (_, sk) in &mut self.one_time {
            let mut bytes = sk.to_bytes();
            bytes.zeroize();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_pool_sizes_and_signatures() {
        let id = Identity::generate().unwrap();
        let (bundle, secrets) = PreKeyBundle::generate(&id, 100, 3).unwrap();
        assert_eq!(bundle.one_time_keys.len(), 100);
        assert_eq!(bundle.signed_pre_keys.len(), 3);
        assert_eq!(secrets.opk_remaining(), 100);
        bundle.verify_signatures().unwrap();
    }

    #[test]
    fn rejects_zero_counts() {
        let id = Identity::generate().unwrap();
        assert!(PreKeyBundle::generate(&id, 0, 3).is_err());
        assert!(PreKeyBundle::generate(&id, 10, 0).is_err());
    }

    #[test]
    fn verification_failure_message_is_safe() {
        let msg = PreKeyBundle::verification_failure_message("mitm");
        assert!(msg.contains("mitm"));
        assert!(!msg.contains("Sov_"));
    }

    #[test]
    fn replenish_when_low() {
        let id = Identity::generate().unwrap();
        let (mut bundle, mut secrets) = PreKeyBundle::generate(&id, 5, 1).unwrap();
        for _ in 0..4 {
            let id = bundle.one_time_keys[0].id;
            let _ = secrets.take_opk(id);
            bundle.one_time_keys.remove(0);
        }
        assert!(secrets.opk_remaining() < OPK_REPLENISH_THRESHOLD);
        bundle
            .replenish_opks(&mut secrets, DEFAULT_OPK_COUNT)
            .unwrap();
        assert!(secrets.opk_remaining() >= DEFAULT_OPK_COUNT);
    }
}
