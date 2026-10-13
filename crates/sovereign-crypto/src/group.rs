//! Hierarchical group keys and membership (Sprint 5 Tasks 5.1–5.3).

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha512;
use zeroize::Zeroize;

use crate::Identity;
use crate::CryptoError;

/// Maximum group size.
pub const MAX_GROUP_MEMBERS: usize = 200;
/// Rotate epoch after this many messages.
pub const EPOCH_MSG_LIMIT: u32 = 100;
/// Rotate epoch after this age.
pub const EPOCH_TIME_LIMIT: Duration = Duration::from_secs(24 * 60 * 60);

/// Opaque member sovereign id.
pub type MemberId = String;

/// Encrypted group metadata (name / avatar ciphertext).
#[derive(Clone, Debug)]
pub struct SealedGroupMeta {
    /// AES-GCM nonce.
    pub nonce: [u8; 12],
    /// Ciphertext.
    pub ciphertext: Vec<u8>,
}

/// A group with hierarchical Master → Epoch → Message keys.
pub struct Group {
    /// Opaque group id.
    pub id: [u8; 32],
    master_group_key: [u8; 32],
    epoch: u64,
    epoch_key: [u8; 32],
    msg_counter: u32,
    epoch_started: Instant,
    members: HashSet<MemberId>,
    admins: HashSet<MemberId>,
    /// Per-member wrapped epoch key (for distribution simulation).
    member_epoch_wraps: HashMap<MemberId, Vec<u8>>,
    meta: Option<SealedGroupMeta>,
}

impl Group {
    /// Create a group with `creator` as sole admin/member.
    pub fn create(creator: &Identity, members: &[MemberId]) -> Result<Self, CryptoError> {
        if members.len() + 1 > MAX_GROUP_MEMBERS {
            return Err(CryptoError::InvalidParameter);
        }
        let mut mgk = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut mgk)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let mut id = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut id)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let epoch_key = derive_epoch(&mgk, 0)?;
        let mut set = HashSet::new();
        set.insert(creator.public_id().to_string());
        for m in members {
            set.insert(m.clone());
        }
        let mut admins = HashSet::new();
        admins.insert(creator.public_id().to_string());
        let mut g = Self {
            id,
            master_group_key: mgk,
            epoch: 0,
            epoch_key,
            msg_counter: 0,
            epoch_started: Instant::now(),
            members: set,
            admins,
            member_epoch_wraps: HashMap::new(),
            meta: None,
        };
        g.redistribute_epoch()?;
        Ok(g)
    }

    /// Current epoch index.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Member count.
    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    /// Whether `id` is a member.
    pub fn contains(&self, id: &str) -> bool {
        self.members.contains(id)
    }

    /// Rotate epoch key (all current members can derive new MKs).
    pub fn rotate_epoch(&mut self) -> Result<[u8; 32], CryptoError> {
        self.epoch = self.epoch.saturating_add(1);
        self.epoch_key = derive_epoch(&self.master_group_key, self.epoch)?;
        self.msg_counter = 0;
        self.epoch_started = Instant::now();
        self.redistribute_epoch()?;
        Ok(self.epoch_key)
    }

    /// Derive the next message key; may auto-rotate on limits.
    pub fn next_message_key(&mut self) -> Result<[u8; 32], CryptoError> {
        if self.msg_counter >= EPOCH_MSG_LIMIT || self.epoch_started.elapsed() >= EPOCH_TIME_LIMIT {
            self.rotate_epoch()?;
        }
        let mk = derive_message_key(&self.epoch_key, self.msg_counter)?;
        self.msg_counter = self.msg_counter.saturating_add(1);
        Ok(mk)
    }

    /// Seal plaintext for the group under the next MK.
    pub fn seal_message(&mut self, plaintext: &[u8]) -> Result<GroupMessage, CryptoError> {
        let index = self.msg_counter;
        let epoch = self.epoch;
        let key = self.next_message_key()?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| CryptoError::InvalidParameter)?;
        let mut nonce = [0u8; 12];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .map_err(|_| CryptoError::AeadFailed)?;
        let mut k = key;
        k.zeroize();
        Ok(GroupMessage {
            epoch,
            index,
            nonce,
            ciphertext,
        })
    }

    /// Open a group message if caller is a current member (has epoch wrap).
    pub fn open_message(
        &self,
        member: &str,
        message: &GroupMessage,
    ) -> Result<Vec<u8>, CryptoError> {
        if !self.members.contains(member) {
            return Err(CryptoError::InvalidParameter);
        }
        if message.epoch != self.epoch {
            return Err(CryptoError::SessionFailed);
        }
        let key = derive_message_key(&self.epoch_key, message.index)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| CryptoError::InvalidParameter)?;
        cipher
            .decrypt(Nonce::from_slice(&message.nonce), message.ciphertext.as_ref())
            .map_err(|_| CryptoError::AeadFailed)
    }

    /// Add a member and rotate epoch (forward secrecy for past).
    pub fn add_member(&mut self, id: MemberId) -> Result<(), CryptoError> {
        if self.members.len() >= MAX_GROUP_MEMBERS {
            return Err(CryptoError::InvalidParameter);
        }
        if !self.members.insert(id) {
            return Err(CryptoError::InvalidParameter);
        }
        self.rotate_epoch()?;
        Ok(())
    }

    /// Remove a member and rotate epoch immediately (blocks future reads).
    pub fn remove_member(&mut self, id: &str) -> Result<(), CryptoError> {
        if !self.members.remove(id) {
            return Err(CryptoError::InvalidParameter);
        }
        self.admins.remove(id);
        self.member_epoch_wraps.remove(id);
        self.rotate_epoch()?;
        Ok(())
    }

    /// Promote/demote admin; rotates MGK (new master) on role change.
    pub fn set_admin(&mut self, id: &str, is_admin: bool) -> Result<(), CryptoError> {
        if !self.members.contains(id) {
            return Err(CryptoError::InvalidParameter);
        }
        if is_admin {
            self.admins.insert(id.to_string());
        } else {
            self.admins.remove(id);
        }
        // MGK rotation
        OsRng
            .try_fill_bytes(&mut self.master_group_key)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        self.rotate_epoch()?;
        Ok(())
    }

    /// Encrypt group metadata under current epoch key.
    pub fn seal_meta(&mut self, name: &str, avatar: &[u8]) -> Result<(), CryptoError> {
        let mut pt = Vec::new();
        pt.extend_from_slice(&(name.len() as u32).to_le_bytes());
        pt.extend_from_slice(name.as_bytes());
        pt.extend_from_slice(avatar);
        let cipher =
            Aes256Gcm::new_from_slice(&self.epoch_key).map_err(|_| CryptoError::InvalidParameter)?;
        let mut nonce = [0u8; 12];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), pt.as_ref())
            .map_err(|_| CryptoError::AeadFailed)?;
        self.meta = Some(SealedGroupMeta { nonce, ciphertext });
        Ok(())
    }

    /// Open sealed metadata.
    pub fn open_meta(&self) -> Result<(String, Vec<u8>), CryptoError> {
        let meta = self.meta.as_ref().ok_or(CryptoError::InvalidParameter)?;
        let cipher =
            Aes256Gcm::new_from_slice(&self.epoch_key).map_err(|_| CryptoError::InvalidParameter)?;
        let pt = cipher
            .decrypt(Nonce::from_slice(&meta.nonce), meta.ciphertext.as_ref())
            .map_err(|_| CryptoError::AeadFailed)?;
        parse_meta_plaintext(&pt)
    }

    /// Test hook: install raw sealed meta under the current epoch key.
    #[cfg(test)]
    fn install_meta_plaintext(&mut self, pt: &[u8]) -> Result<(), CryptoError> {
        let cipher =
            Aes256Gcm::new_from_slice(&self.epoch_key).map_err(|_| CryptoError::InvalidParameter)?;
        let mut nonce = [0u8; 12];
        OsRng
            .try_fill_bytes(&mut nonce)
            .map_err(|_| CryptoError::RNGUnavailable)?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce), pt)
            .map_err(|_| CryptoError::AeadFailed)?;
        self.meta = Some(SealedGroupMeta { nonce, ciphertext });
        Ok(())
    }

    fn redistribute_epoch(&mut self) -> Result<(), CryptoError> {
        self.member_epoch_wraps.clear();
        for m in &self.members {
            // Deterministic wrap stub: HKDF(epoch_key, member_id) — not wire-secure pairing;
            // real delivery uses pairwise sessions (out of scope).
            let wrap = derive_wrap(&self.epoch_key, m.as_bytes())?;
            self.member_epoch_wraps.insert(m.clone(), wrap.to_vec());
        }
        Ok(())
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.master_group_key.zeroize();
        self.epoch_key.zeroize();
    }
}

/// Wire group ciphertext.
#[derive(Clone, Debug)]
pub struct GroupMessage {
    /// Epoch when sealed.
    pub epoch: u64,
    /// Message index within epoch.
    pub index: u32,
    /// Nonce.
    pub nonce: [u8; 12],
    /// Ciphertext + tag.
    pub ciphertext: Vec<u8>,
}

fn derive_epoch(mgk: &[u8; 32], epoch: u64) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha512>::new(Some(b"SovereignChat_Group_v1"), mgk);
    let mut out = [0u8; 32];
    hk.expand(&epoch.to_le_bytes(), &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

fn derive_message_key(epoch_key: &[u8; 32], index: u32) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha512>::new(Some(b"SovereignChat_GroupMK_v1"), epoch_key);
    let mut out = [0u8; 32];
    hk.expand(&index.to_le_bytes(), &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

fn derive_wrap(epoch_key: &[u8; 32], member: &[u8]) -> Result<[u8; 32], CryptoError> {
    let hk = Hkdf::<Sha512>::new(Some(b"SovereignChat_GroupWrap_v1"), epoch_key);
    let mut out = [0u8; 32];
    hk.expand(member, &mut out)
        .map_err(|_| CryptoError::KdfFailed)?;
    Ok(out)
}

fn parse_meta_plaintext(pt: &[u8]) -> Result<(String, Vec<u8>), CryptoError> {
    if pt.len() < 4 {
        return Err(CryptoError::InvalidParameter);
    }
    let n = u32::from_le_bytes(pt[0..4].try_into().unwrap()) as usize;
    if 4 + n > pt.len() {
        return Err(CryptoError::InvalidParameter);
    }
    let name = String::from_utf8(pt[4..4 + n].to_vec()).map_err(|_| CryptoError::InvalidParameter)?;
    Ok((name, pt[4 + n..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn create_rotate_and_meta() {
        let creator = Identity::generate().unwrap();
        let mut g = Group::create(&creator, &["bob".into()]).unwrap();
        assert_eq!(g.member_count(), 2);
        let e0 = g.epoch();
        g.rotate_epoch().unwrap();
        assert_eq!(g.epoch(), e0 + 1);
        g.seal_meta("crew", b"avatar").unwrap();
        let (name, av) = g.open_meta().unwrap();
        assert_eq!(name, "crew");
        assert_eq!(av, b"avatar");
    }

    #[test]
    fn add_cannot_read_past_remove_cannot_read_future() {
        let creator = Identity::generate().unwrap();
        let alice = creator.public_id().to_string();
        let mut g = Group::create(&creator, &[]).unwrap();
        let past = g.seal_message(b"past").unwrap();
        g.add_member("newbie".into()).unwrap();
        // Newbie is member but past epoch messages fail
        assert!(g.open_message("newbie", &past).is_err());
        let future = g.seal_message(b"future").unwrap();
        assert_eq!(g.open_message(&alice, &future).unwrap(), b"future");
        g.remove_member("newbie").unwrap();
        let after = g.seal_message(b"after-remove").unwrap();
        assert!(g.open_message("newbie", &after).is_err());
        assert_eq!(g.open_message(&alice, &after).unwrap(), b"after-remove");
    }

    #[test]
    fn admin_change_rotates_and_size_limit() {
        let creator = Identity::generate().unwrap();
        let mut g = Group::create(&creator, &["a".into()]).unwrap();
        let e = g.epoch();
        g.set_admin("a", true).unwrap();
        assert!(g.epoch() > e);
        assert!(g.set_admin("missing", true).is_err());
        // Fill to max
        let creator2 = Identity::generate().unwrap();
        let mut big = Group::create(&creator2, &[]).unwrap();
        for i in 0..(MAX_GROUP_MEMBERS - 1) {
            big.add_member(format!("m{i}")).unwrap();
        }
        assert!(big.add_member("overflow".into()).is_err());
    }

    #[test]
    fn message_flow_and_epoch_msg_limit() {
        let creator = Identity::generate().unwrap();
        let id = creator.public_id().to_string();
        let mut g = Group::create(&creator, &[]).unwrap();
        let start = Instant::now();
        for i in 0..10u32 {
            let m = g.seal_message(format!("m{i}").as_bytes()).unwrap();
            assert_eq!(g.open_message(&id, &m).unwrap(), format!("m{i}").as_bytes());
        }
        assert!(start.elapsed().as_secs() < 5);
        // Force epoch rotate via msg limit
        let e = g.epoch();
        for _ in 0..EPOCH_MSG_LIMIT + 1 {
            let _ = g.next_message_key().unwrap();
        }
        assert!(g.epoch() > e);
        assert!(g.open_meta().is_err());
        assert!(g.remove_member("nope").is_err());
        assert!(g.add_member(id.clone()).is_err()); // already member
        g.set_admin(&id, false).unwrap(); // demote path
        assert!(Group::create(&creator, &vec!["x".into(); MAX_GROUP_MEMBERS]).is_err());
        g.install_meta_plaintext(&[1, 0, 0, 0]).unwrap(); // claims len=1 but no bytes
        assert!(g.open_meta().is_err());
        g.install_meta_plaintext(&[0xff, 0xff, 0xff, 0xff, b'a']).unwrap();
        assert!(g.open_meta().is_err());
        assert!(parse_meta_plaintext(&[]).is_err());
        assert!(parse_meta_plaintext(&[1, 0, 0, 0]).is_err()); // claimed len beyond buffer
        assert!(parse_meta_plaintext(&[0, 0, 0, 0, 0xff]).is_ok()); // empty name
        assert!(parse_meta_plaintext(&[1, 0, 0, 0, 0xff]).is_err()); // invalid utf8
    }
}
