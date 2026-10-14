//! C ABI for Flutter MethodChannels `sovereign.identity` / `sovereign.message` (TASK-087).
//!
//! # Security
//!
//! All AEAD runs in [`sovereign_crypto`]. Never log PIN, plaintext, or key material.
//! Callers must free buffers returned via [`sov_buf_free`].
//!
//! # Errors
//!
//! Return codes: `0` ok, `1` AEAD/crypto failure, `2` invalid argument, `3` internal.

#![deny(missing_docs)]

#[cfg(target_os = "android")]
mod android;

use std::collections::HashMap;
use std::ptr;
use std::slice;
use std::sync::Mutex;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::Sha256;
use sovereign_crypto::{Identity, SealedIdentity};
use zeroize::Zeroize;

/// Success.
pub const SOV_OK: i32 = 0;
/// AEAD / crypto failure (wrong PIN, corrupt blob, etc.).
pub const SOV_AEAD_FAILED: i32 = 1;
/// Null pointer or empty required input.
pub const SOV_INVALID_ARG: i32 = 2;
/// Internal / allocation failure.
pub const SOV_INTERNAL: i32 = 3;

static CONV_KEYS: Mutex<Option<HashMap<String, [u8; 32]>>> = Mutex::new(None);
static ROOT_KEY: Mutex<Option<[u8; 32]>> = Mutex::new(None);

fn with_root_key<F, T>(f: F) -> Result<T, i32>
where
    F: FnOnce(&[u8; 32]) -> Result<T, i32>,
{
    let mut guard = ROOT_KEY.lock().map_err(|_| SOV_INTERNAL)?;
    if guard.is_none() {
        let mut k = [0u8; 32];
        OsRng.fill_bytes(&mut k);
        *guard = Some(k);
    }
    let key = guard.as_ref().ok_or(SOV_INTERNAL)?;
    f(key)
}

fn conversation_key(root: &[u8; 32], conversation_id: &str) -> Result<[u8; 32], i32> {
    let mut map = CONV_KEYS.lock().map_err(|_| SOV_INTERNAL)?;
    if map.is_none() {
        *map = Some(HashMap::new());
    }
    let m = map.as_mut().ok_or(SOV_INTERNAL)?;
    if let Some(k) = m.get(conversation_id) {
        return Ok(*k);
    }
    let hk = Hkdf::<Sha256>::new(Some(root.as_slice()), conversation_id.as_bytes());
    let mut okm = [0u8; 32];
    hk.expand(b"sovereign.message.v1", &mut okm)
        .map_err(|_| SOV_INTERNAL)?;
    m.insert(conversation_id.to_string(), okm);
    Ok(okm)
}

fn alloc_bytes(data: &[u8]) -> Result<*mut u8, i32> {
    if data.is_empty() {
        // Non-null empty: allocate 1 byte sentinel? Prefer null + len 0.
        return Ok(ptr::null_mut());
    }
    let layout = std::alloc::Layout::from_size_align(data.len(), 1).map_err(|_| SOV_INTERNAL)?;
    unsafe {
        let p = std::alloc::alloc(layout);
        if p.is_null() {
            return Err(SOV_INTERNAL);
        }
        ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
        Ok(p)
    }
}

/// Free a buffer previously returned by this library (`len` must match).
///
/// # Safety
///
/// `ptr` must be null or a pointer from this crate with the given `len`.
#[no_mangle]
pub unsafe extern "C" fn sov_buf_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    let layout = std::alloc::Layout::from_size_align(len, 1).unwrap_or_else(|_| {
        std::alloc::Layout::from_size_align(1, 1).expect("layout")
    });
    // Best-effort zeroize before free.
    let slice = slice::from_raw_parts_mut(ptr, len);
    slice.zeroize();
    std::alloc::dealloc(ptr, layout);
}

/// Generate identity and seal under PIN → public_id UTF-8 + sealed blob bytes.
///
/// # Safety
///
/// All out-pointers must be valid. Caller frees with [`sov_buf_free`].
#[no_mangle]
pub unsafe extern "C" fn sov_identity_generate_and_seal(
    pin: *const u8,
    pin_len: usize,
    public_id_out: *mut *mut u8,
    public_id_len: *mut usize,
    sealed_out: *mut *mut u8,
    sealed_len: *mut usize,
) -> i32 {
    if pin.is_null()
        || public_id_out.is_null()
        || public_id_len.is_null()
        || sealed_out.is_null()
        || sealed_len.is_null()
    {
        return SOV_INVALID_ARG;
    }
    if pin_len == 0 {
        return SOV_INVALID_ARG;
    }
    let pin = match std::str::from_utf8(slice::from_raw_parts(pin, pin_len)) {
        Ok(s) => s,
        Err(_) => return SOV_INVALID_ARG,
    };
    let identity = match Identity::generate() {
        Ok(i) => i,
        Err(_) => return SOV_AEAD_FAILED,
    };
    let sealed = match identity.seal_with_pin(pin) {
        Ok(s) => s,
        Err(_) => return SOV_AEAD_FAILED,
    };
    let pid = identity.public_id().as_bytes();
    let sealed_bytes = sealed.to_bytes();
    let p_pid = match alloc_bytes(pid) {
        Ok(p) => p,
        Err(c) => return c,
    };
    let p_sealed = match alloc_bytes(&sealed_bytes) {
        Ok(p) => p,
        Err(c) => {
            sov_buf_free(p_pid, pid.len());
            return c;
        }
    };
    *public_id_out = p_pid;
    *public_id_len = pid.len();
    *sealed_out = p_sealed;
    *sealed_len = sealed_bytes.len();
    SOV_OK
}

/// Unseal identity blob with PIN → public_id UTF-8.
///
/// # Safety
///
/// Out-pointers must be valid. Caller frees public_id with [`sov_buf_free`].
#[no_mangle]
pub unsafe extern "C" fn sov_identity_unseal(
    sealed: *const u8,
    sealed_len: usize,
    pin: *const u8,
    pin_len: usize,
    public_id_out: *mut *mut u8,
    public_id_len: *mut usize,
) -> i32 {
    if sealed.is_null()
        || pin.is_null()
        || public_id_out.is_null()
        || public_id_len.is_null()
        || sealed_len == 0
        || pin_len == 0
    {
        return SOV_INVALID_ARG;
    }
    let pin = match std::str::from_utf8(slice::from_raw_parts(pin, pin_len)) {
        Ok(s) => s,
        Err(_) => return SOV_INVALID_ARG,
    };
    let sealed_slice = slice::from_raw_parts(sealed, sealed_len);
    let sealed = match SealedIdentity::from_bytes(sealed_slice) {
        Ok(s) => s,
        Err(_) => return SOV_AEAD_FAILED,
    };
    let identity = match Identity::unseal_with_pin(&sealed, pin) {
        Ok(i) => i,
        Err(_) => return SOV_AEAD_FAILED,
    };
    let pid = identity.public_id().as_bytes();
    let p_pid = match alloc_bytes(pid) {
        Ok(p) => p,
        Err(c) => return c,
    };
    *public_id_out = p_pid;
    *public_id_len = pid.len();
    SOV_OK
}

fn aead_seal(key: &[u8; 32], plaintext: &[u8], aad: &[u8]) -> Result<Vec<u8>, i32> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| SOV_AEAD_FAILED)?;
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            aes_gcm::aead::Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| SOV_AEAD_FAILED)?;
    let mut out = Vec::with_capacity(12 + ct.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

fn aead_open(key: &[u8; 32], sealed: &[u8], aad: &[u8]) -> Result<Vec<u8>, i32> {
    if sealed.len() < 12 + 16 {
        return Err(SOV_AEAD_FAILED);
    }
    let (nonce, ct) = sealed.split_at(12);
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| SOV_AEAD_FAILED)?;
    cipher
        .decrypt(
            Nonce::from_slice(nonce),
            aes_gcm::aead::Payload { msg: ct, aad },
        )
        .map_err(|_| SOV_AEAD_FAILED)
}

/// Seal plaintext for a conversation id (process-local AEAD session key).
///
/// Uses AES-256-GCM from the same stack as `sovereign-crypto` (TASK-087). Full
/// Double Ratchet establish remains a soft gap ([`_config/ffi-flutter-message.md`]).
///
/// # Safety
///
/// Out-pointers must be valid. Caller frees ciphertext with [`sov_buf_free`].
#[no_mangle]
pub unsafe extern "C" fn sov_message_seal(
    conversation_id: *const u8,
    conversation_id_len: usize,
    plaintext: *const u8,
    plaintext_len: usize,
    ciphertext_out: *mut *mut u8,
    ciphertext_len: *mut usize,
) -> i32 {
    if conversation_id.is_null()
        || plaintext.is_null()
        || ciphertext_out.is_null()
        || ciphertext_len.is_null()
        || conversation_id_len == 0
        || plaintext_len == 0
    {
        return SOV_INVALID_ARG;
    }
    let cid = match std::str::from_utf8(slice::from_raw_parts(
        conversation_id,
        conversation_id_len,
    )) {
        Ok(s) => s,
        Err(_) => return SOV_INVALID_ARG,
    };
    let pt = slice::from_raw_parts(plaintext, plaintext_len);
    let sealed = match with_root_key(|root| {
        let key = conversation_key(root, cid)?;
        aead_seal(&key, pt, cid.as_bytes())
    }) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let p = match alloc_bytes(&sealed) {
        Ok(p) => p,
        Err(c) => return c,
    };
    *ciphertext_out = p;
    *ciphertext_len = sealed.len();
    SOV_OK
}

/// Open ciphertext for a conversation id.
///
/// # Safety
///
/// Out-pointers must be valid. Caller frees plaintext with [`sov_buf_free`].
#[no_mangle]
pub unsafe extern "C" fn sov_message_open(
    conversation_id: *const u8,
    conversation_id_len: usize,
    ciphertext: *const u8,
    ciphertext_len: usize,
    plaintext_out: *mut *mut u8,
    plaintext_len: *mut usize,
) -> i32 {
    if conversation_id.is_null()
        || ciphertext.is_null()
        || plaintext_out.is_null()
        || plaintext_len.is_null()
        || conversation_id_len == 0
        || ciphertext_len == 0
    {
        return SOV_INVALID_ARG;
    }
    let cid = match std::str::from_utf8(slice::from_raw_parts(
        conversation_id,
        conversation_id_len,
    )) {
        Ok(s) => s,
        Err(_) => return SOV_INVALID_ARG,
    };
    let ct = slice::from_raw_parts(ciphertext, ciphertext_len);
    let plain = match with_root_key(|root| {
        let key = conversation_key(root, cid)?;
        aead_open(&key, ct, cid.as_bytes())
    }) {
        Ok(p) => p,
        Err(c) => return c,
    };
    let p = match alloc_bytes(&plain) {
        Ok(p) => p,
        Err(c) => return c,
    };
    *plaintext_out = p;
    *plaintext_len = plain.len();
    SOV_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_seal_unseal_round_trip() {
        unsafe {
            let pin = b"correct-pin";
            let mut pid: *mut u8 = ptr::null_mut();
            let mut pid_len: usize = 0;
            let mut sealed: *mut u8 = ptr::null_mut();
            let mut sealed_len: usize = 0;
            assert_eq!(
                sov_identity_generate_and_seal(
                    pin.as_ptr(),
                    pin.len(),
                    &mut pid,
                    &mut pid_len,
                    &mut sealed,
                    &mut sealed_len,
                ),
                SOV_OK
            );
            assert!(!pid.is_null());
            assert!(sealed_len > 20);
            let mut pid2: *mut u8 = ptr::null_mut();
            let mut pid2_len: usize = 0;
            assert_eq!(
                sov_identity_unseal(
                    sealed,
                    sealed_len,
                    pin.as_ptr(),
                    pin.len(),
                    &mut pid2,
                    &mut pid2_len,
                ),
                SOV_OK
            );
            let s1 = std::str::from_utf8(slice::from_raw_parts(pid, pid_len)).unwrap();
            let s2 = std::str::from_utf8(slice::from_raw_parts(pid2, pid2_len)).unwrap();
            assert_eq!(s1, s2);
            assert!(s1.starts_with("Sov_"));
            // Wrong PIN fails.
            assert_eq!(
                sov_identity_unseal(
                    sealed,
                    sealed_len,
                    b"wrong-pin!!".as_ptr(),
                    11,
                    &mut pid2,
                    &mut pid2_len,
                ),
                SOV_AEAD_FAILED
            );
            sov_buf_free(pid, pid_len);
            sov_buf_free(pid2, pid2_len);
            sov_buf_free(sealed, sealed_len);
        }
    }

    #[test]
    fn message_seal_open_not_plaintext_prefix() {
        unsafe {
            let cid = b"c1";
            let pt = b"hello-secret";
            let mut ct: *mut u8 = ptr::null_mut();
            let mut ct_len: usize = 0;
            assert_eq!(
                sov_message_seal(
                    cid.as_ptr(),
                    cid.len(),
                    pt.as_ptr(),
                    pt.len(),
                    &mut ct,
                    &mut ct_len,
                ),
                SOV_OK
            );
            let sealed = slice::from_raw_parts(ct, ct_len);
            // Must not be fixture SMSG marker + recoverable plaintext prefix.
            assert!(!(sealed.len() >= 4 && sealed[0] == 0x53 && sealed[1] == 0x4d));
            assert!(!sealed.windows(pt.len()).any(|w| w == pt));
            let mut out: *mut u8 = ptr::null_mut();
            let mut out_len: usize = 0;
            assert_eq!(
                sov_message_open(
                    cid.as_ptr(),
                    cid.len(),
                    ct,
                    ct_len,
                    &mut out,
                    &mut out_len,
                ),
                SOV_OK
            );
            assert_eq!(slice::from_raw_parts(out, out_len), pt.as_slice());
            sov_buf_free(ct, ct_len);
            sov_buf_free(out, out_len);
        }
    }
}
