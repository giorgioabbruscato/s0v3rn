//! JNI bindings for Flutter MethodChannels (Android).

use jni::objects::{JByteArray, JObject, JString};
use jni::sys::{jbyteArray, jstring};
use jni::JNIEnv;

use crate::{
    sov_buf_free, sov_identity_generate_and_seal, sov_identity_unseal, sov_message_open,
    sov_message_seal, SOV_OK,
};

fn throw_crypto(env: &mut JNIEnv, code: i32) {
    let msg = match code {
        crate::SOV_AEAD_FAILED => "AEAD_FAILED",
        crate::SOV_INVALID_ARG => "INVALID_ARG",
        _ => "INTERNAL",
    };
    let _ = env.throw_new("java/lang/IllegalStateException", msg);
}

/// `SovereignCryptoPlugin.nativeGenerateAndSeal(pin) -> byte[][] { publicIdUtf8, sealed }`
#[no_mangle]
pub unsafe extern "system" fn Java_chat_sovereign_sovereignchat_SovereignCryptoPlugin_nativeGenerateAndSeal<
    'local,
>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    pin: JString<'local>,
) -> jbyteArray {
    let pin_str: String = match env.get_string(&pin) {
        Ok(s) => s.into(),
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let pin_bytes = pin_str.as_bytes();
    let mut pid: *mut u8 = std::ptr::null_mut();
    let mut pid_len: usize = 0;
    let mut sealed: *mut u8 = std::ptr::null_mut();
    let mut sealed_len: usize = 0;
    let rc = sov_identity_generate_and_seal(
        pin_bytes.as_ptr(),
        pin_bytes.len(),
        &mut pid,
        &mut pid_len,
        &mut sealed,
        &mut sealed_len,
    );
    if rc != SOV_OK {
        throw_crypto(&mut env, rc);
        return std::ptr::null_mut();
    }
    // Pack: [4-byte BE pid_len][pid][sealed]
    let mut packed = Vec::with_capacity(4 + pid_len + sealed_len);
    packed.extend_from_slice(&(pid_len as u32).to_be_bytes());
    if pid_len > 0 {
        packed.extend_from_slice(std::slice::from_raw_parts(pid, pid_len));
    }
    if sealed_len > 0 {
        packed.extend_from_slice(std::slice::from_raw_parts(sealed, sealed_len));
    }
    sov_buf_free(pid, pid_len);
    sov_buf_free(sealed, sealed_len);
    match env.byte_array_from_slice(&packed) {
        Ok(arr) => arr.into_raw(),
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INTERNAL);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_chat_sovereign_sovereignchat_SovereignCryptoPlugin_nativeUnseal<
    'local,
>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    sealed: JByteArray<'local>,
    pin: JString<'local>,
) -> jstring {
    let sealed_vec = match env.convert_byte_array(&sealed) {
        Ok(v) => v,
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let pin_str: String = match env.get_string(&pin) {
        Ok(s) => s.into(),
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let pin_bytes = pin_str.as_bytes();
    let mut pid: *mut u8 = std::ptr::null_mut();
    let mut pid_len: usize = 0;
    let rc = sov_identity_unseal(
        sealed_vec.as_ptr(),
        sealed_vec.len(),
        pin_bytes.as_ptr(),
        pin_bytes.len(),
        &mut pid,
        &mut pid_len,
    );
    if rc != SOV_OK {
        throw_crypto(&mut env, rc);
        return std::ptr::null_mut();
    }
    let s = std::str::from_utf8(std::slice::from_raw_parts(pid, pid_len)).unwrap_or("");
    let out = match env.new_string(s) {
        Ok(j) => j.into_raw(),
        Err(_) => {
            sov_buf_free(pid, pid_len);
            throw_crypto(&mut env, crate::SOV_INTERNAL);
            return std::ptr::null_mut();
        }
    };
    sov_buf_free(pid, pid_len);
    out
}

#[no_mangle]
pub unsafe extern "system" fn Java_chat_sovereign_sovereignchat_SovereignCryptoPlugin_nativeMessageSeal<
    'local,
>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    conversation_id: JString<'local>,
    plaintext: JByteArray<'local>,
) -> jbyteArray {
    let cid: String = match env.get_string(&conversation_id) {
        Ok(s) => s.into(),
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let pt = match env.convert_byte_array(&plaintext) {
        Ok(v) => v,
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let cid_bytes = cid.as_bytes();
    let mut ct: *mut u8 = std::ptr::null_mut();
    let mut ct_len: usize = 0;
    let rc = sov_message_seal(
        cid_bytes.as_ptr(),
        cid_bytes.len(),
        pt.as_ptr(),
        pt.len(),
        &mut ct,
        &mut ct_len,
    );
    if rc != SOV_OK {
        throw_crypto(&mut env, rc);
        return std::ptr::null_mut();
    }
    let slice = if ct_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(ct, ct_len)
    };
    let arr = match env.byte_array_from_slice(slice) {
        Ok(a) => a.into_raw(),
        Err(_) => {
            sov_buf_free(ct, ct_len);
            throw_crypto(&mut env, crate::SOV_INTERNAL);
            return std::ptr::null_mut();
        }
    };
    sov_buf_free(ct, ct_len);
    arr
}

#[no_mangle]
pub unsafe extern "system" fn Java_chat_sovereign_sovereignchat_SovereignCryptoPlugin_nativeMessageOpen<
    'local,
>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    conversation_id: JString<'local>,
    ciphertext: JByteArray<'local>,
) -> jbyteArray {
    let cid: String = match env.get_string(&conversation_id) {
        Ok(s) => s.into(),
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let ct = match env.convert_byte_array(&ciphertext) {
        Ok(v) => v,
        Err(_) => {
            throw_crypto(&mut env, crate::SOV_INVALID_ARG);
            return std::ptr::null_mut();
        }
    };
    let cid_bytes = cid.as_bytes();
    let mut pt: *mut u8 = std::ptr::null_mut();
    let mut pt_len: usize = 0;
    let rc = sov_message_open(
        cid_bytes.as_ptr(),
        cid_bytes.len(),
        ct.as_ptr(),
        ct.len(),
        &mut pt,
        &mut pt_len,
    );
    if rc != SOV_OK {
        throw_crypto(&mut env, rc);
        return std::ptr::null_mut();
    }
    let slice = if pt_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(pt, pt_len)
    };
    let arr = match env.byte_array_from_slice(slice) {
        Ok(a) => a.into_raw(),
        Err(_) => {
            sov_buf_free(pt, pt_len);
            throw_crypto(&mut env, crate::SOV_INTERNAL);
            return std::ptr::null_mut();
        }
    };
    sov_buf_free(pt, pt_len);
    arr
}
