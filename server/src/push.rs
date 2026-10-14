//! Privacy-preserving push dispatch (FEAT-072 / ADR-003).
//!
//! Node emits **wake-only** provider payloads — never plaintext bodies, titles,
//! or server-asserted display names. Real FCM/APNs HTTP delivery is designed
//! here; live device-lab tokens remain a soft gap.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

/// Forbidden keys in provider data payloads (ADR-003).
const FORBIDDEN: &[&str] = &[
    "body",
    "message",
    "preview",
    "title",
    "sender",
    "sender_name",
    "subject",
    "plaintext",
];

/// Opaque device registration (no PII).
#[derive(Debug, Clone)]
pub struct PushRegistration {
    /// Opaque device id.
    pub device_id: String,
    /// Provider push token (device secret — never log).
    pub push_token: String,
    /// `fcm` | `apns` | `mock`.
    pub provider: String,
    /// Optional owner `Sov_…` for DSAR unregister (TASK-105); empty if unbound.
    pub owner_id: String,
    /// Unix seconds when registered (TASK-082 TTL).
    pub registered_at: u64,
}

/// Build a wake-only JSON object for FCM/APNs data messages.
///
/// # Errors
/// Returns `Err` if caller-supplied extra keys violate ADR-003.
pub fn wake_only_payload(device_hint: &str, extras: &[(&str, &str)]) -> Result<Value, String> {
    let mut map = serde_json::Map::new();
    map.insert("type".into(), json!("wake"));
    if !device_hint.is_empty() {
        map.insert("device_hint".into(), json!(device_hint));
    }
    for (k, v) in extras {
        let lower = k.to_ascii_lowercase();
        if FORBIDDEN.contains(&lower.as_str()) {
            return Err(format!("forbidden push key: {k}"));
        }
        map.insert((*k).into(), json!(v));
    }
    Ok(Value::Object(map))
}

/// Validate provider payload keys (mirror of Dart `PushPayload.validateWakeOnly`).
pub fn validate_wake_only(data: &Value) -> bool {
    let Some(obj) = data.as_object() else {
        return false;
    };
    for key in obj.keys() {
        if FORBIDDEN.contains(&key.to_ascii_lowercase().as_str()) {
            return false;
        }
    }
    match obj.get("type").and_then(|v| v.as_str()) {
        Some("wake") | Some("sealed") | None => true,
        Some(_) => false,
    }
}

/// Push provider trait — FCM/APNs/mock implementations.
pub trait PushProvider: Send + Sync {
    /// Dispatch a wake-only payload to `token`. Returns Ok on accept.
    fn send_wake(&self, token: &str, payload: &Value) -> Result<(), String>;
}

/// In-memory mock for unit tests / CI (no network).
#[derive(Default)]
pub struct MockPushProvider {
    /// Recorded (token_fingerprint, payload) pairs — token truncated.
    pub sent: Mutex<Vec<(String, Value)>>,
}

impl PushProvider for MockPushProvider {
    fn send_wake(&self, token: &str, payload: &Value) -> Result<(), String> {
        if !validate_wake_only(payload) {
            return Err("payload not wake-only".into());
        }
        let finger = if token.len() > 8 {
            format!("{}…", &token[..8])
        } else {
            "****".into()
        };
        self.sent
            .lock()
            .map_err(|_| "lock".to_string())?
            .push((finger, payload.clone()));
        Ok(())
    }
}

/// Designed FCM HTTP v1 stub — builds request shape; does not call Google.
///
/// Soft gap: live OAuth + device token lab.
pub struct FcmProviderStub {
    /// Project id (non-secret).
    pub project_id: String,
}

impl PushProvider for FcmProviderStub {
    fn send_wake(&self, token: &str, payload: &Value) -> Result<(), String> {
        if !validate_wake_only(payload) {
            return Err("payload not wake-only".into());
        }
        if token.is_empty() || self.project_id.is_empty() {
            return Err("missing fcm config".into());
        }
        // Request shape only — no network (device-lab soft gap).
        let _request = json!({
            "message": {
                "token": "<redacted>",
                "data": payload,
            }
        });
        let _ = _request;
        Ok(())
    }
}

/// Designed APNs stub — alert-less data-only wake; no network.
///
/// Soft gap: live `.p8` auth + device token lab.
pub struct ApnsProviderStub {
    /// Bundle id.
    pub topic: String,
}

impl PushProvider for ApnsProviderStub {
    fn send_wake(&self, token: &str, payload: &Value) -> Result<(), String> {
        if !validate_wake_only(payload) {
            return Err("payload not wake-only".into());
        }
        if token.is_empty() || self.topic.is_empty() {
            return Err("missing apns config".into());
        }
        let _request = json!({
            "aps": { "content-available": 1 },
            "data": payload,
        });
        let _ = _request;
        Ok(())
    }
}

/// In-memory device push directory + dispatch helper.
#[derive(Default)]
pub struct PushDirectory {
    by_device: Mutex<HashMap<String, PushRegistration>>,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl PushDirectory {
    /// Register or replace opaque token with capacity + TTL (TASK-082).
    ///
    /// Returns `Err("PUSH_CAPACITY")` when at `max_entries` and device is new.
    pub fn register(
        &self,
        mut reg: PushRegistration,
        max_entries: usize,
        ttl_secs: u64,
    ) -> Result<(), String> {
        if reg.device_id.is_empty() || reg.push_token.is_empty() {
            return Err("PUSH_REGISTER_FAILED".into());
        }
        if reg.registered_at == 0 {
            reg.registered_at = unix_now();
        }
        let mut guard = self.by_device.lock().map_err(|_| "lock".to_string())?;
        let now = unix_now();
        if ttl_secs > 0 {
            guard.retain(|_, r| now.saturating_sub(r.registered_at) < ttl_secs);
        }
        if let Some(existing) = guard.get(&reg.device_id) {
            // TASK-106: foreign identity cannot hijack another owner's device slot.
            if !existing.owner_id.is_empty() && existing.owner_id != reg.owner_id {
                return Err("PUSH_OWNER_MISMATCH".into());
            }
        }
        let replacing = guard.contains_key(&reg.device_id);
        if !replacing && max_entries > 0 && guard.len() >= max_entries {
            return Err("PUSH_CAPACITY".into());
        }
        if reg.owner_id.is_empty() {
            return Err("PUSH_OWNER_REQUIRED".into());
        }
        guard.insert(reg.device_id.clone(), reg);
        Ok(())
    }

    /// Remove one device if owned by `owner_id` (TASK-106). Returns whether removed.
    pub fn unregister_device(&self, device_id: &str, owner_id: &str) -> Result<bool, String> {
        if device_id.is_empty() || owner_id.is_empty() {
            return Ok(false);
        }
        let mut guard = self.by_device.lock().map_err(|_| "lock".to_string())?;
        match guard.get(device_id) {
            Some(reg) if reg.owner_id == owner_id => {
                guard.remove(device_id);
                Ok(true)
            }
            Some(_) => Err("PUSH_OWNER_MISMATCH".into()),
            None => Ok(false),
        }
    }

    /// Remove all registrations bound to `owner_id` (DSAR erase). Returns count removed.
    pub fn unregister_owner(&self, owner_id: &str) -> Result<u64, String> {
        if owner_id.is_empty() {
            return Ok(0);
        }
        let mut guard = self.by_device.lock().map_err(|_| "lock".to_string())?;
        let before = guard.len();
        guard.retain(|_, reg| reg.owner_id != owner_id);
        Ok((before - guard.len()) as u64)
    }

    /// Whether any device remains for `owner_id`.
    pub fn owner_registered(&self, owner_id: &str) -> bool {
        self.by_device
            .lock()
            .map(|g| g.values().any(|r| r.owner_id == owner_id))
            .unwrap_or(false)
    }

    /// Wake all registered devices via `provider` (wake-only payload).
    pub fn dispatch_wake<P: PushProvider + ?Sized>(
        &self,
        provider: &P,
        device_hint: &str,
    ) -> Result<usize, String> {
        let payload = wake_only_payload(device_hint, &[])?;
        let guard = self.by_device.lock().map_err(|_| "lock".to_string())?;
        let mut n = 0;
        for reg in guard.values() {
            provider.send_wake(&reg.push_token, &payload)?;
            n += 1;
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_payload_rejects_body() {
        assert!(wake_only_payload("d1", &[("body", "hi")]).is_err());
        let ok = wake_only_payload("d1", &[("device_hint", "x")]).unwrap();
        assert!(validate_wake_only(&ok));
    }

    #[test]
    fn mock_dispatch_records_wake_only() {
        let dir = PushDirectory::default();
        dir.register(
            PushRegistration {
                device_id: "dev-1".into(),
                push_token: "fcm-opaque-token-xyz".into(),
                provider: "mock".into(),
                owner_id: "Sov_test".into(),
                registered_at: 0,
            },
            10,
            3600,
        )
        .unwrap();
        let mock = MockPushProvider::default();
        assert_eq!(dir.dispatch_wake(&mock, "hint").unwrap(), 1);
        let sent = mock.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert!(validate_wake_only(&sent[0].1));
        assert!(!sent[0].0.contains("opaque-token-xyz"));
        assert!(dir.owner_registered("Sov_test"));
        assert_eq!(dir.unregister_owner("Sov_test").unwrap(), 1);
        assert!(!dir.owner_registered("Sov_test"));
    }

    #[test]
    fn push_capacity_rejects() {
        let dir = PushDirectory::default();
        dir.register(
            PushRegistration {
                device_id: "a".into(),
                push_token: "t".into(),
                provider: "mock".into(),
                owner_id: "Sov_a".into(),
                registered_at: 0,
            },
            1,
            0,
        )
        .unwrap();
        let err = dir
            .register(
                PushRegistration {
                    device_id: "b".into(),
                    push_token: "t2".into(),
                    provider: "mock".into(),
                    owner_id: "Sov_b".into(),
                    registered_at: 0,
                },
                1,
                0,
            )
            .unwrap_err();
        assert_eq!(err, "PUSH_CAPACITY");
        let hijack = dir
            .register(
                PushRegistration {
                    device_id: "a".into(),
                    push_token: "stolen".into(),
                    provider: "mock".into(),
                    owner_id: "Sov_eve".into(),
                    registered_at: 0,
                },
                1,
                0,
            )
            .unwrap_err();
        assert_eq!(hijack, "PUSH_OWNER_MISMATCH");
    }

    #[test]
    fn fcm_apns_stubs_accept_wake() {
        let p = wake_only_payload("", &[]).unwrap();
        FcmProviderStub {
            project_id: "demo".into(),
        }
        .send_wake("tok", &p)
        .unwrap();
        ApnsProviderStub {
            topic: "org.sovereignchat.app".into(),
        }
        .send_wake("tok", &p)
        .unwrap();
        assert!(FcmProviderStub {
            project_id: "".into()
        }
        .send_wake("tok", &p)
        .is_err());
    }
}
