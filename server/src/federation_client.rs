//! Outbound federation HTTP(S) client (FEAT-050).
//!
//! Supports `http://` and `https://` peers (TLS-aware via reqwest/rustls).
//! Never logs ciphertext, sovereign IDs, or private keys.

use std::time::Duration;

use serde::Deserialize;
use serde_json::json;
use tracing::{debug, warn};

/// Outbound federation errors (safe for logs).
#[derive(Debug)]
pub enum FedClientError {
    /// Peer unreachable / transport failure.
    Unreachable,
    /// Request timed out.
    Timeout,
    /// Unexpected HTTP status or body.
    Unexpected,
    /// Invalid peer base URL.
    InvalidPeer,
}

/// Thin client for peer federation REST APIs.
#[derive(Clone)]
pub struct FederationClient {
    http: reqwest::Client,
}

impl FederationClient {
    /// Build client with short timeouts (no cookie jar; no redirects to odd schemes).
    pub fn new() -> Result<Self, FedClientError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(3))
            .build()
            .map_err(|_| FedClientError::Unreachable)?;
        Ok(Self { http })
    }

    fn normalize_base(peer: &str) -> Result<String, FedClientError> {
        let p = peer.trim().trim_end_matches('/');
        if p.is_empty() || !(p.starts_with("http://") || p.starts_with("https://")) {
            return Err(FedClientError::InvalidPeer);
        }
        Ok(p.to_string())
    }

    /// POST `/federation/v1/handshake` to `peer`.
    pub async fn handshake(
        &self,
        peer: &str,
        self_id: &str,
        dpa_accepted: bool,
    ) -> Result<HandshakeReply, FedClientError> {
        let base = Self::normalize_base(peer)?;
        let url = format!("{base}/federation/v1/handshake");
        debug!(target: "sovereign_node::federation", %url, tls = base.starts_with("https://"), "outbound handshake");
        let resp = self
            .http
            .post(&url)
            .json(&json!({
                "peer_server": self_id,
                "dpa_accepted": dpa_accepted,
            }))
            .send()
            .await
            .map_err(map_reqwest)?;
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "handshake peer status");
            return Err(FedClientError::Unexpected);
        }
        resp.json::<HandshakeReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)
    }

    /// POST `/federation/v1/message/relay` with ciphertext hex only (no plaintext).
    pub async fn relay(
        &self,
        peer: &str,
        home_server: &str,
        ciphertext: &[u8],
    ) -> Result<RelayReply, FedClientError> {
        let base = Self::normalize_base(peer)?;
        let url = format!("{base}/federation/v1/message/relay");
        debug!(target: "sovereign_node::federation", %url, bytes = ciphertext.len(), "outbound relay");
        let resp = self
            .http
            .post(&url)
            .json(&json!({
                "home_server": home_server,
                "ciphertext_hex": hex::encode(ciphertext),
            }))
            .send()
            .await
            .map_err(map_reqwest)?;
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "relay peer status");
            return Err(FedClientError::Unexpected);
        }
        resp.json::<RelayReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)
    }

    /// GET `/federation/v1/user/lookup` — does not log `sovereign_id`.
    pub async fn lookup(&self, peer: &str, sovereign_id: &str) -> Result<LookupReply, FedClientError> {
        let base = Self::normalize_base(peer)?;
        let url = format!("{base}/federation/v1/user/lookup");
        debug!(target: "sovereign_node::federation", %url, "outbound lookup");
        let resp = self
            .http
            .get(&url)
            .query(&[("sovereign_id", sovereign_id)])
            .send()
            .await
            .map_err(map_reqwest)?;
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "lookup peer status");
            return Err(FedClientError::Unexpected);
        }
        resp.json::<LookupReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)
    }
}

impl Default for FederationClient {
    fn default() -> Self {
        Self::new().expect("reqwest client")
    }
}

fn map_reqwest(err: reqwest::Error) -> FedClientError {
    if err.is_timeout() {
        FedClientError::Timeout
    } else {
        FedClientError::Unreachable
    }
}

/// Handshake JSON response.
#[derive(Debug, Deserialize)]
pub struct HandshakeReply {
    /// Success flag.
    pub ok: bool,
    /// Peer-reported reputation.
    #[serde(default)]
    pub reputation: f64,
}

/// Relay JSON response.
#[derive(Debug, Deserialize)]
pub struct RelayReply {
    /// Whether stored.
    pub relayed: bool,
    /// Opaque message id.
    #[serde(default)]
    pub message_id: String,
}

/// Lookup JSON response.
#[derive(Debug, Deserialize)]
pub struct LookupReply {
    /// Public sovereign id (API response; not logged by this client).
    pub sovereign_id: String,
    /// Home server node id.
    pub home_server: String,
}
