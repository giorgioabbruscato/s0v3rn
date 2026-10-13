//! Emergency-web WASM surface (FEAT-058 / FEAT-059).
//!
//! Exposes identity seal/unseal, public id, and device pairing helpers.
//! No PIN/mnemonic/channel-key logging. Browser code must not reimplement cryptography.

use sovereign_crypto::{
    accept_offer, decode_response, encode_response, DeviceRegistry, PairingOffer,
    DEFAULT_PAIRING_TTL, Identity,
};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

fn map_err(msg: &str) -> JsValue {
    JsValue::from_str(msg)
}

thread_local! {
    static REGISTRY: RefCell<DeviceRegistry> = RefCell::new(DeviceRegistry::new());
    static PENDING_OFFER: RefCell<Option<PairingOffer>> = RefCell::new(None);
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

/// Create a QR pairing offer; stores primary ephemeral until `pairingComplete`.
#[wasm_bindgen(js_name = pairingCreateOffer)]
pub fn pairing_create_offer(label: &str) -> Result<String, JsValue> {
    let (offer, qr) =
        PairingOffer::create(label, DEFAULT_PAIRING_TTL).map_err(|_| map_err("Pairing failed"))?;
    PENDING_OFFER.with(|p| *p.borrow_mut() = Some(offer));
    Ok(qr)
}

/// Accept offer QR; returns JSON `{ response, device_id }` (response is wire for primary).
#[wasm_bindgen(js_name = pairingAcceptOffer)]
pub fn pairing_accept_offer(qr: &str) -> Result<JsValue, JsValue> {
    let (response, _key) = accept_offer(qr).map_err(|_| map_err("Pairing failed"))?;
    let device_id = response.device_id.as_str().to_string();
    let wire = encode_response(&response);
    REGISTRY.with(|r| {
        r.borrow_mut()
            .link(response.device_id.clone(), "peer")
            .map_err(|_| map_err("Pairing failed"))
    })?;
    let obj = js_sys::Object::new();
    js_sys::Reflect::set(&obj, &"response".into(), &wire.into())
        .map_err(|_| map_err("Pairing failed"))?;
    js_sys::Reflect::set(&obj, &"device_id".into(), &device_id.into())
        .map_err(|_| map_err("Pairing failed"))?;
    Ok(obj.into())
}

/// Primary completes pairing with acceptor response wire; links device in registry.
#[wasm_bindgen(js_name = pairingComplete)]
pub fn pairing_complete(response_wire: &str, label: &str) -> Result<String, JsValue> {
    let response = decode_response(response_wire).map_err(|_| map_err("Pairing failed"))?;
    let device_id = response.device_id.as_str().to_string();
    PENDING_OFFER.with(|p| {
        let offer = p.borrow_mut().take().ok_or_else(|| map_err("Pairing failed"))?;
        let _key = offer
            .complete(&response)
            .map_err(|_| map_err("Pairing failed"))?;
        Ok::<(), JsValue>(())
    })?;
    REGISTRY.with(|r| {
        r.borrow_mut()
            .link(
                sovereign_crypto::DeviceId::from_hex(&device_id)
                    .map_err(|_| map_err("Pairing failed"))?,
                label,
            )
            .map_err(|_| map_err("Pairing failed"))
    })?;
    Ok(device_id)
}

/// JSON array of `{ id, label, revoked }`.
#[wasm_bindgen(js_name = devicesList)]
pub fn devices_list() -> Result<JsValue, JsValue> {
    REGISTRY.with(|r| {
        let arr = js_sys::Array::new();
        for d in r.borrow().list() {
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"id".into(), &d.id.as_str().into())
                .map_err(|_| map_err("List failed"))?;
            js_sys::Reflect::set(&obj, &"label".into(), &d.label.clone().into())
                .map_err(|_| map_err("List failed"))?;
            js_sys::Reflect::set(&obj, &"revoked".into(), &JsValue::from_bool(d.revoked))
                .map_err(|_| map_err("List failed"))?;
            arr.push(&obj);
        }
        Ok(arr.into())
    })
}

/// Revoke a linked device by hex id.
#[wasm_bindgen(js_name = devicesRevoke)]
pub fn devices_revoke(device_id_hex: &str) -> Result<(), JsValue> {
    let id =
        sovereign_crypto::DeviceId::from_hex(device_id_hex).map_err(|_| map_err("Revoke failed"))?;
    REGISTRY.with(|r| {
        r.borrow_mut()
            .revoke(&id)
            .map_err(|_| map_err("Revoke failed"))
    })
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

    #[test]
    fn pairing_registry_native() {
        let (offer, qr) = PairingOffer::create("b", DEFAULT_PAIRING_TTL).unwrap();
        let (response, key_b) = accept_offer(&qr).unwrap();
        let key_a = offer.complete(&response).unwrap();
        let sealed = key_a.seal(b"x").unwrap();
        assert_eq!(key_b.open(&sealed).unwrap(), b"x");
        let mut reg = DeviceRegistry::new();
        reg.link(offer.device_id.clone(), "b").unwrap();
        assert_eq!(reg.list_active().len(), 1);
        reg.revoke(&offer.device_id).unwrap();
        assert!(reg.list_active().is_empty());
    }
}
