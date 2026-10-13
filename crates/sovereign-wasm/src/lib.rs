//! Emergency-web WASM surface (FEAT-058).
//!
//! Exposes identity seal/unseal and public id only. No PIN/mnemonic logging.
//! Browser code must not reimplement cryptography in TypeScript.

use sovereign_crypto::Identity;
use wasm_bindgen::prelude::*;

fn map_err(msg: &str) -> JsValue {
    JsValue::from_str(msg)
}

/// Generate identity, seal with PIN, return JSON `{ public_id, sealed_hex }`.
#[wasm_bindgen(js_name = identityGenerateSeal)]
pub fn identity_generate_seal(pin: &str) -> Result<JsValue, JsValue> {
    if pin.len() < 4 {
        return Err(map_err("Unlock failed"));
    }
    let id = Identity::generate().map_err(|_| map_err("Keystore unavailable"))?;
    let public_id = id.public_id().to_string();
    let sealed = id
        .seal_with_pin(pin)
        .map_err(|_| map_err("Unlock failed"))?;
    let obj = js_sys::Object::new();
    js_sys::Reflect::set(&obj, &"public_id".into(), &public_id.into())
        .map_err(|_| map_err("Keystore unavailable"))?;
    js_sys::Reflect::set(
        &obj,
        &"sealed_hex".into(),
        &hex::encode(sealed.to_bytes()).into(),
    )
    .map_err(|_| map_err("Keystore unavailable"))?;
    Ok(obj.into())
}

/// Unseal sealed_hex with PIN; returns public_id.
#[wasm_bindgen(js_name = identityUnseal)]
pub fn identity_unseal(sealed_hex: &str, pin: &str) -> Result<String, JsValue> {
    let bytes = hex::decode(sealed_hex).map_err(|_| map_err("Corrupt identity"))?;
    let sealed =
        sovereign_crypto::SealedIdentity::from_bytes(&bytes).map_err(|_| map_err("Corrupt identity"))?;
    let id = Identity::unseal_with_pin(&sealed, pin).map_err(|_| map_err("Unlock failed"))?;
    Ok(id.public_id().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_seal_unseal_roundtrip_native() {
        // Native rlib path (no wasm bindgen runtime).
        let id = Identity::generate().unwrap();
        let sealed = id.seal_with_pin("1234").unwrap();
        let hex = hex::encode(sealed.to_bytes());
        let bytes = hex::decode(&hex).unwrap();
        let sealed2 = sovereign_crypto::SealedIdentity::from_bytes(&bytes).unwrap();
        let out = Identity::unseal_with_pin(&sealed2, "1234").unwrap();
        assert_eq!(out.public_id(), id.public_id());
    }
}
