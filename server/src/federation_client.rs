//! Outbound federation HTTP(S) client (FEAT-050 / TASK-085).
//!
//! Supports `http://` and `https://` peers (TLS-aware via reqwest/rustls).
//! Validates signed peer JSON; does **not** follow redirects (SSRF residual).
//! Never logs ciphertext, sovereign IDs, or private keys.

use std::collections::HashMap;
use std::time::Duration;

use serde::Deserialize;
use serde_json::json;
use sovereign_crypto::Identity;
use tracing::{debug, warn};

use crate::config::FederationConfig;
use crate::federation_auth::{
    handshake_ack_message, handshake_req_message, lookup_message, relay_ack_message, sign_hex,
    unix_now, verify_enrolled,
};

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
    /// Peer response failed signature / enrollment checks (TASK-085).
    Integrity,
    /// Local signing key missing for outbound authenticated calls.
    MissingSigningKey,
}

/// Thin client for peer federation REST APIs.
pub struct FederationClient {
    http: reqwest::Client,
    cfg: FederationConfig,
    identity: Option<Identity>,
    #[allow(dead_code)]
    self_id: String,
}

impl FederationClient {
    /// Build client with short timeouts and **no redirect following** (TASK-085).
    pub fn new() -> Result<Self, FedClientError> {
        Self::from_parts(FederationConfig::default(), String::new())
    }

    /// Build from node federation config + local node id.
    pub fn from_config(cfg: &FederationConfig, self_id: &str) -> Result<Self, FedClientError> {
        Self::from_parts(cfg.clone(), self_id.to_string())
    }

    fn from_parts(cfg: FederationConfig, self_id: String) -> Result<Self, FedClientError> {
        let identity = crate::federation_auth::local_identity(&cfg);
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| FedClientError::Unreachable)?;
        Ok(Self {
            http,
            cfg,
            identity,
            self_id,
        })
    }

    fn normalize_base(peer: &str) -> Result<String, FedClientError> {
        let p = peer.trim().trim_end_matches('/');
        if p.is_empty() || !(p.starts_with("http://") || p.starts_with("https://")) {
            return Err(FedClientError::InvalidPeer);
        }
        Ok(p.to_string())
    }

    fn expected_peer_node(&self, peer_url: &str) -> Option<String> {
        self.cfg
            .node_id_for_url(peer_url)
            .map(|s| s.to_string())
    }

    /// POST `/federation/v1/handshake` to `peer` with signed challenge.
    pub async fn handshake(
        &self,
        peer: &str,
        self_id: &str,
        dpa_accepted: bool,
    ) -> Result<HandshakeReply, FedClientError> {
        let base = Self::normalize_base(peer)?;
        let url = format!("{base}/federation/v1/handshake");
        let identity = self.identity.as_ref().ok_or(FedClientError::MissingSigningKey)?;
        let ts = unix_now().to_string();
        let nonce = hex::encode(rand_nonce());
        let msg = handshake_req_message(self_id, &ts, &nonce, dpa_accepted);
        let signature = sign_hex(identity, &msg);
        debug!(target: "sovereign_node::federation", %url, tls = base.starts_with("https://"), "outbound handshake");
        let resp = self
            .http
            .post(&url)
            .json(&json!({
                "peer_server": self_id,
                "dpa_accepted": dpa_accepted,
                "timestamp": ts,
                "nonce": nonce,
                "signature": signature,
            }))
            .send()
            .await
            .map_err(map_reqwest)?;
        if resp.status().is_redirection() {
            warn!(target: "sovereign_node::federation", "handshake refused redirect");
            return Err(FedClientError::Integrity);
        }
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "handshake peer status");
            return Err(FedClientError::Unexpected);
        }
        let reply = resp
            .json::<HandshakeReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)?;
        self.verify_handshake_ack(&base, &reply)?;
        Ok(reply)
    }

    fn verify_handshake_ack(&self, peer_url: &str, reply: &HandshakeReply) -> Result<(), FedClientError> {
        if reply.signature.is_empty() || reply.timestamp.is_empty() || reply.nonce.is_empty() {
            return Err(FedClientError::Integrity);
        }
        let mapped = self.expected_peer_node(peer_url);
        let signer = if !reply.peer_server.is_empty() {
            reply.peer_server.clone()
        } else {
            mapped.clone().ok_or(FedClientError::Integrity)?
        };
        if let Some(expected) = mapped {
            if expected != signer {
                return Err(FedClientError::Integrity);
            }
        }
        let msg = handshake_ack_message(
            &signer,
            reply.ok,
            reply.reputation,
            &reply.timestamp,
            &reply.nonce,
        );
        if !verify_enrolled(&self.cfg, &signer, &msg, &reply.signature) {
            return Err(FedClientError::Integrity);
        }
        Ok(())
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
        if resp.status().is_redirection() {
            return Err(FedClientError::Integrity);
        }
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "relay peer status");
            return Err(FedClientError::Unexpected);
        }
        let reply = resp
            .json::<RelayReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)?;
        self.verify_relay_ack(&base, &reply)?;
        Ok(reply)
    }

    fn verify_relay_ack(&self, peer_url: &str, reply: &RelayReply) -> Result<(), FedClientError> {
        if reply.signature.is_empty() {
            return Err(FedClientError::Integrity);
        }
        let mapped = self.expected_peer_node(peer_url);
        let signer = if !reply.peer_server.is_empty() {
            reply.peer_server.clone()
        } else {
            mapped.ok_or(FedClientError::Integrity)?
        };
        let msg = relay_ack_message(
            &signer,
            reply.relayed,
            &reply.message_id,
            &reply.timestamp,
            &reply.nonce,
        );
        if !verify_enrolled(&self.cfg, &signer, &msg, &reply.signature) {
            return Err(FedClientError::Integrity);
        }
        Ok(())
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
        if resp.status().is_redirection() {
            return Err(FedClientError::Integrity);
        }
        if resp.status().as_u16() == 404 {
            return Err(FedClientError::Unexpected);
        }
        if !resp.status().is_success() {
            warn!(target: "sovereign_node::federation", status = %resp.status(), "lookup peer status");
            return Err(FedClientError::Unexpected);
        }
        let reply = resp
            .json::<LookupReply>()
            .await
            .map_err(|_| FedClientError::Unexpected)?;
        self.verify_lookup(&base, &reply)?;
        Ok(reply)
    }

    fn verify_lookup(&self, peer_url: &str, reply: &LookupReply) -> Result<(), FedClientError> {
        if reply.signature.is_empty() || reply.home_server.is_empty() {
            return Err(FedClientError::Integrity);
        }
        // Signer is the claimed home_server; must be enrolled and match URL mapping when set.
        if let Some(expected) = self.expected_peer_node(peer_url) {
            if expected != reply.home_server {
                // Peer may return another enrolled home; still require signature by home_server.
                if !self.cfg.is_enrolled(&reply.home_server) {
                    return Err(FedClientError::Integrity);
                }
            }
        } else if !self.cfg.is_enrolled(&reply.home_server) {
            return Err(FedClientError::Integrity);
        }
        let msg = lookup_message(
            &reply.sovereign_id,
            &reply.home_server,
            &reply.timestamp,
            &reply.nonce,
        );
        if !verify_enrolled(&self.cfg, &reply.home_server, &msg, &reply.signature) {
            return Err(FedClientError::Integrity);
        }
        Ok(())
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

fn rand_nonce() -> [u8; 16] {
    use rand::RngCore;
    let mut n = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut n);
    n
}

/// Handshake JSON response.
#[derive(Debug, Deserialize)]
pub struct HandshakeReply {
    /// Success flag.
    pub ok: bool,
    /// Peer-reported reputation (server-clamped; still signed).
    #[serde(default)]
    pub reputation: f64,
    /// Responder node id.
    #[serde(default)]
    pub peer_server: String,
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub nonce: String,
    #[serde(default)]
    pub signature: String,
}

/// Relay JSON response.
#[derive(Debug, Deserialize)]
pub struct RelayReply {
    /// Whether stored.
    pub relayed: bool,
    /// Opaque message id.
    #[serde(default)]
    pub message_id: String,
    #[serde(default)]
    pub peer_server: String,
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub nonce: String,
    #[serde(default)]
    pub signature: String,
}

/// Lookup JSON response.
#[derive(Debug, Deserialize)]
pub struct LookupReply {
    /// Public sovereign id (API response; not logged by this client).
    pub sovereign_id: String,
    /// Home server node id.
    pub home_server: String,
    #[serde(default)]
    pub timestamp: String,
    #[serde(default)]
    pub nonce: String,
    #[serde(default)]
    pub signature: String,
}

/// Helper for tests: build peer_node_ids map.
pub fn url_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(u, id)| (u.trim().trim_end_matches('/').to_string(), (*id).to_string()))
        .collect()
}
