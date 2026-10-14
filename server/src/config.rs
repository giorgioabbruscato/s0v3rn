//! Node configuration (TOML + environment overrides).

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use rand::RngCore;
use serde::Deserialize;
use thiserror::Error;

/// Top-level config file.
#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    /// Node section.
    pub node: NodeConfig,
    /// Swarm section.
    pub swarm: SwarmConfig,
    /// Federation section.
    #[serde(default)]
    pub federation: FederationConfig,
    /// Large-tier IPFS backend (FEAT-049).
    #[serde(default)]
    pub ipfs: IpfsConfig,
    /// Abuse controls (TASK-082 / SC-HIGH-005).
    #[serde(default)]
    pub abuse: AbuseConfig,
    /// REST HTTP hardening (TASK-084 / SC-HIGH-004).
    #[serde(default)]
    pub http: HttpConfig,
}

/// `[abuse]` — rate limits, PoW, size/TTL caps (TASK-082).
#[derive(Clone, Debug, Deserialize)]
pub struct AbuseConfig {
    /// Max `POST /api/v1/messages` per peer fingerprint / minute.
    #[serde(default = "default_msg_rate")]
    pub message_rate_per_min: i64,
    /// Tighter limit for recovery vault create.
    #[serde(default = "default_recovery_rate")]
    pub recovery_rate_per_min: i64,
    /// Tighter limit for federation relay.
    #[serde(default = "default_federation_rate")]
    pub federation_rate_per_min: i64,
    /// Push register rate / minute.
    #[serde(default = "default_push_rate")]
    pub push_rate_per_min: i64,
    /// Prekey upload/download rate / minute (per fingerprint bucket).
    #[serde(default = "default_prekey_rate")]
    pub prekey_rate_per_min: i64,
    /// Optional swarm GET enumeration throttle.
    #[serde(default = "default_swarm_get_rate")]
    pub swarm_get_rate_per_min: i64,
    /// gRPC RouteMessage rate / minute.
    #[serde(default = "default_grpc_rate")]
    pub grpc_route_rate_per_min: i64,
    /// Max in-memory push registrations.
    #[serde(default = "default_push_max")]
    pub push_max_entries: usize,
    /// Push registration TTL seconds (0 = no expiry).
    #[serde(default = "default_push_ttl")]
    pub push_ttl_secs: u64,
    /// Minimum message TTL seconds.
    #[serde(default = "default_ttl_min")]
    pub ttl_min_secs: i64,
    /// Maximum message TTL seconds (Phase-4 style upper bound).
    #[serde(default = "default_ttl_max")]
    pub ttl_max_secs: i64,
    /// Max ciphertext bytes on REST store (align onion 4 KiB).
    #[serde(default = "default_ct_max")]
    pub ciphertext_max_bytes: usize,
    /// Axum default body limit bytes.
    #[serde(default = "default_body_limit")]
    pub body_limit_bytes: usize,
    /// Require PoW on message store.
    #[serde(default = "default_true_abuse")]
    pub pow_required: bool,
    /// Minimum accepted PoW difficulty (clamped ≥ crypto MIN_DIFFICULTY).
    #[serde(default = "default_pow_min")]
    pub pow_min_difficulty: u32,
}

fn default_msg_rate() -> i64 {
    60
}
fn default_recovery_rate() -> i64 {
    10
}
fn default_federation_rate() -> i64 {
    20
}
fn default_push_rate() -> i64 {
    30
}
fn default_prekey_rate() -> i64 {
    100
}
fn default_swarm_get_rate() -> i64 {
    120
}
fn default_grpc_rate() -> i64 {
    60
}
fn default_push_max() -> usize {
    10_000
}
fn default_push_ttl() -> u64 {
    30 * 24 * 3600
}
fn default_ttl_min() -> i64 {
    60
}
fn default_ttl_max() -> i64 {
    30 * 24 * 3600
}
fn default_ct_max() -> usize {
    4096
}
fn default_body_limit() -> usize {
    64 * 1024
}
fn default_true_abuse() -> bool {
    true
}
fn default_pow_min() -> u32 {
    100
}

impl Default for AbuseConfig {
    fn default() -> Self {
        Self {
            message_rate_per_min: default_msg_rate(),
            recovery_rate_per_min: default_recovery_rate(),
            federation_rate_per_min: default_federation_rate(),
            push_rate_per_min: default_push_rate(),
            prekey_rate_per_min: default_prekey_rate(),
            swarm_get_rate_per_min: default_swarm_get_rate(),
            grpc_route_rate_per_min: default_grpc_rate(),
            push_max_entries: default_push_max(),
            push_ttl_secs: default_push_ttl(),
            ttl_min_secs: default_ttl_min(),
            ttl_max_secs: default_ttl_max(),
            ciphertext_max_bytes: default_ct_max(),
            body_limit_bytes: default_body_limit(),
            pow_required: default_true_abuse(),
            pow_min_difficulty: default_pow_min(),
        }
    }
}

/// `[ipfs]` — stub (default) or live Kubo HTTP API.
#[derive(Clone, Debug, Deserialize)]
pub struct IpfsConfig {
    /// Use live Kubo/HTTP API when true.
    #[serde(default)]
    pub live: bool,
    /// API base URL, e.g. `http://127.0.0.1:5001`.
    #[serde(default)]
    pub api_url: String,
}

impl Default for IpfsConfig {
    fn default() -> Self {
        Self {
            live: false,
            api_url: String::new(),
        }
    }
}

/// `[http]` — REST secure defaults (TASK-084).
///
/// In-process HTTPS is not shipped; non-lab public REST binds require
/// `tls_terminated=true` asserting a reverse-proxy TLS + HSTS edge.
#[derive(Clone, Debug, Deserialize)]
pub struct HttpConfig {
    /// Operator asserts TLS terminates at a reverse proxy (document HSTS there).
    /// Required for non-lab non-loopback REST binds.
    #[serde(default)]
    pub tls_terminated: bool,
    /// Explicit CORS allow-list. Empty = no `Access-Control-Allow-Origin` for browsers.
    /// Never mirrors arbitrary `Origin` with credentials.
    #[serde(default)]
    pub cors_origins: Vec<String>,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            tls_terminated: false,
            cors_origins: Vec::new(),
        }
    }
}

/// Documented lab SQLCipher fixtures (SC-HIGH-003). Never use outside an explicit lab profile.
pub const LAB_SAMPLE_DB_KEY_HEX: &str =
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// Second lab fixture used by federation compose overlays.
pub const LAB_FEDERATION_DB_KEY_HEX: &str =
    "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

fn is_lab_sample_db_key(hex: &str) -> bool {
    let lower = hex.to_ascii_lowercase();
    lower == LAB_SAMPLE_DB_KEY_HEX || lower == LAB_FEDERATION_DB_KEY_HEX
}

/// `[node]` table.
#[derive(Clone, Debug, Deserialize)]
pub struct NodeConfig {
    /// Node id (`auto-generate` → random hex).
    pub id: String,
    /// REST bind address.
    pub bind_address: String,
    /// gRPC bind address.
    #[serde(default = "default_grpc")]
    pub grpc_address: String,
    /// Data directory for SQLite.
    pub data_dir: PathBuf,
    /// 32-byte hex SQLCipher key (file encryption at rest) + optional column AEAD.
    pub db_key_hex: String,
    /// Explicit lab profile: allows documented sample `db_key_hex` (TASK-104 / FEAT-079).
    /// Set via TOML `lab = true` or `SOVEREIGN_LAB=1`. Non-lab must use a unique key.
    #[serde(default)]
    pub lab: bool,
    /// Capability auth (TASK-078 / ADR §4.3). Non-lab must set `require = true`.
    #[serde(default)]
    pub capability_auth: CapabilityAuthConfig,
    /// gRPC TLS 1.3 settings (FEAT-048).
    #[serde(default)]
    pub grpc_tls: GrpcTlsConfig,
}

/// `[node.capability_auth]` — Ed25519 REST capability envelope (TASK-078).
#[derive(Clone, Debug, Deserialize)]
pub struct CapabilityAuthConfig {
    /// When true, `/api/v1/*` and `/federation/v1/*` require a valid capability signature.
    #[serde(default)]
    pub require: bool,
    /// Max |now − timestamp| skew in seconds (default 300).
    #[serde(default = "default_skew")]
    pub max_skew_secs: u64,
}

fn default_skew() -> u64 {
    300
}

impl Default for CapabilityAuthConfig {
    fn default() -> Self {
        Self {
            require: false,
            max_skew_secs: default_skew(),
        }
    }
}

/// gRPC TLS / mTLS termination (tonic + rustls). Production: `require = true` + client CA.
#[derive(Clone, Debug, Deserialize)]
pub struct GrpcTlsConfig {
    /// When true, refuse to start without readable cert/key **and** client CA (mTLS).
    #[serde(default)]
    pub require: bool,
    /// Server certificate PEM path.
    #[serde(default)]
    pub cert_path: PathBuf,
    /// Server private key PEM path (never log contents).
    #[serde(default)]
    pub key_path: PathBuf,
    /// Pinned client CA PEM for mutual TLS (TASK-083). Required when `require = true`.
    #[serde(default)]
    pub client_ca_path: PathBuf,
}

impl Default for GrpcTlsConfig {
    fn default() -> Self {
        Self {
            require: false,
            cert_path: PathBuf::new(),
            key_path: PathBuf::new(),
            client_ca_path: PathBuf::new(),
        }
    }
}

/// Whether a bind string is loopback (`127.0.0.1`, `::1`, `localhost`).
pub fn addr_is_loopback(addr: &str) -> bool {
    if let Ok(sa) = addr.parse::<std::net::SocketAddr>() {
        return sa.ip().is_loopback();
    }
    let host = addr
        .rsplit_once(':')
        .map(|(h, _)| h.trim_matches(|c| c == '[' || c == ']'))
        .unwrap_or(addr);
    matches!(host, "127.0.0.1" | "::1" | "localhost")
}

fn default_grpc() -> String {
    // TASK-083: loopback default; non-lab refuses non-loopback without mTLS.
    "127.0.0.1:8444".into()
}

/// `[swarm]` table.
#[derive(Clone, Debug, Deserialize)]
pub struct SwarmConfig {
    /// Assignment strategy.
    pub assignment: String,
    /// Rotation period in hours.
    pub rotation_hours: u64,
}

/// `[federation]` table.
#[derive(Clone, Debug, Deserialize)]
pub struct FederationConfig {
    /// Whether federation endpoints are enabled (default **false** until peer auth is configured).
    #[serde(default)]
    pub enabled: bool,
    /// Seed peer base URLs (`http://` or `https://`) for outbound handshake/relay/lookup (FEAT-050).
    #[serde(default)]
    pub peers: Vec<String>,
    /// Allow-listed peer `node_id` → Ed25519 verifying key (32-byte hex) (TASK-085).
    #[serde(default)]
    pub peer_keys: HashMap<String, String>,
    /// Normalized peer base URL → `node_id` for outbound response verification (TASK-085).
    #[serde(default)]
    pub peer_node_ids: HashMap<String, String>,
    /// This node's 32-byte hex master entropy for federation Ed25519 signing (TASK-085).
    /// Never log. Lab Compose may use documented fixtures; non-lab must be unique.
    #[serde(default)]
    pub signing_key_hex: String,
}

impl Default for FederationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            peers: Vec::new(),
            peer_keys: HashMap::new(),
            peer_node_ids: HashMap::new(),
            signing_key_hex: String::new(),
        }
    }
}

impl FederationConfig {
    /// Whether `node_id` is enrolled (allow-listed with a verifying key).
    pub fn is_enrolled(&self, node_id: &str) -> bool {
        self.peer_keys.contains_key(node_id)
    }

    /// Parse enrolled verifying key for `node_id`.
    pub fn verifying_key(&self, node_id: &str) -> Option<[u8; 32]> {
        let hex = self.peer_keys.get(node_id)?;
        let bytes = hex::decode(hex).ok()?;
        if bytes.len() != 32 {
            return None;
        }
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        Some(out)
    }

    /// Resolve peer URL → enrolled node id (normalized trim / no trailing slash).
    pub fn node_id_for_url(&self, url: &str) -> Option<&str> {
        let n = url.trim().trim_end_matches('/');
        self.peer_node_ids
            .get(n)
            .map(|s| s.as_str())
            .or_else(|| {
                self.peer_node_ids.iter().find_map(|(k, v)| {
                    if k.trim().trim_end_matches('/') == n {
                        Some(v.as_str())
                    } else {
                        None
                    }
                })
            })
    }
}

/// Config load failures.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// I/O.
    #[error("config io: {0}")]
    Io(#[from] std::io::Error),
    /// TOML parse.
    #[error("config parse: {0}")]
    Parse(#[from] toml::de::Error),
    /// Invalid field.
    #[error("invalid config: {0}")]
    Invalid(String),
}

impl Config {
    /// Load from TOML path then apply `SOVEREIGN_*` env overrides.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = fs::read_to_string(path)?;
        let mut cfg: Config = toml::from_str(&text)?;
        if let Ok(v) = env::var("SOVEREIGN_BIND_ADDRESS") {
            cfg.node.bind_address = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_GRPC_ADDRESS") {
            cfg.node.grpc_address = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_DATA_DIR") {
            cfg.node.data_dir = PathBuf::from(v);
        }
        if let Ok(v) = env::var("SOVEREIGN_DB_KEY_HEX") {
            cfg.node.db_key_hex = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_LAB") {
            cfg.node.lab = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_CAPABILITY_AUTH_REQUIRE") {
            cfg.node.capability_auth.require = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_NODE_ID") {
            cfg.node.id = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_GRPC_TLS_REQUIRE") {
            cfg.node.grpc_tls.require = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_GRPC_TLS_CERT") {
            cfg.node.grpc_tls.cert_path = PathBuf::from(v);
        }
        if let Ok(v) = env::var("SOVEREIGN_GRPC_TLS_KEY") {
            cfg.node.grpc_tls.key_path = PathBuf::from(v);
        }
        if let Ok(v) = env::var("SOVEREIGN_GRPC_TLS_CLIENT_CA") {
            cfg.node.grpc_tls.client_ca_path = PathBuf::from(v);
        }
        if let Ok(v) = env::var("SOVEREIGN_IPFS_LIVE") {
            cfg.ipfs.live = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_IPFS_API") {
            cfg.ipfs.api_url = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_FEDERATION_PEERS") {
            cfg.federation.peers = v
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
        if let Ok(v) = env::var("SOVEREIGN_FEDERATION_ENABLED") {
            cfg.federation.enabled = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_FEDERATION_SIGNING_KEY_HEX") {
            cfg.federation.signing_key_hex = v;
        }
        if let Ok(v) = env::var("SOVEREIGN_HTTP_TLS_TERMINATED") {
            cfg.http.tls_terminated = matches!(
                v.to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
        }
        if let Ok(v) = env::var("SOVEREIGN_HTTP_CORS_ORIGINS") {
            cfg.http.cors_origins = v
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
        if cfg.node.id == "auto-generate" || cfg.node.id.is_empty() {
            let mut bytes = [0u8; 16];
            rand::rngs::OsRng.fill_bytes(&mut bytes);
            cfg.node.id = hex::encode(bytes);
        }
        if hex::decode(&cfg.node.db_key_hex)
            .map(|b| b.len() != 32)
            .unwrap_or(true)
        {
            return Err(ConfigError::Invalid(
                "db_key_hex must be 32 bytes hex".into(),
            ));
        }
        // TASK-104 / SC-HIGH-003: sample lab keys are public — refuse outside lab profile.
        if is_lab_sample_db_key(&cfg.node.db_key_hex) && !cfg.node.lab {
            return Err(ConfigError::Invalid(
                "refusing documented lab SQLCipher key outside lab profile; set a unique \
                 SOVEREIGN_DB_KEY_HEX (32-byte hex) or set SOVEREIGN_LAB=1 / node.lab=true for \
                 local lab only (rotate if this key was ever used on a reachable host)"
                    .into(),
            ));
        }
        // TASK-078: non-lab must enforce capability auth (fail closed).
        if !cfg.node.lab && !cfg.node.capability_auth.require {
            return Err(ConfigError::Invalid(
                "non-lab profile requires node.capability_auth.require=true \
                 (or SOVEREIGN_CAPABILITY_AUTH_REQUIRE=1); lab may disable for local smoke only"
                    .into(),
            ));
        }
        if cfg.node.grpc_tls.require {
            if cfg.node.grpc_tls.cert_path.as_os_str().is_empty()
                || cfg.node.grpc_tls.key_path.as_os_str().is_empty()
                || cfg.node.grpc_tls.client_ca_path.as_os_str().is_empty()
            {
                return Err(ConfigError::Invalid(
                    "grpc_tls.require=true needs cert_path, key_path, and client_ca_path \
                     (or SOVEREIGN_GRPC_TLS_CERT/KEY/CLIENT_CA) for mTLS"
                        .into(),
                ));
            }
            if !cfg.node.grpc_tls.cert_path.is_file()
                || !cfg.node.grpc_tls.key_path.is_file()
                || !cfg.node.grpc_tls.client_ca_path.is_file()
            {
                return Err(ConfigError::Invalid(
                    "grpc TLS cert/key/client CA PEM files missing (refusing insecure start)"
                        .into(),
                ));
            }
        }
        // TASK-083 / TASK-084: non-lab off-loopback gRPC requires mTLS (`require=true`).
        if !cfg.node.lab && !addr_is_loopback(&cfg.node.grpc_address) {
            if !cfg.node.grpc_tls.require {
                return Err(ConfigError::Invalid(
                    "non-lab non-loopback gRPC requires grpc_tls.require=true (mTLS) or \
                     bind 127.0.0.1 / ::1 (TASK-083/084)"
                        .into(),
                ));
            }
        }
        // TASK-084: non-lab public REST requires documented reverse-proxy TLS termination.
        if !cfg.node.lab && !addr_is_loopback(&cfg.node.bind_address) {
            if !cfg.http.tls_terminated {
                return Err(ConfigError::Invalid(
                    "non-lab non-loopback REST requires http.tls_terminated=true \
                     (or SOVEREIGN_HTTP_TLS_TERMINATED=1) asserting reverse-proxy TLS+HSTS, \
                     or bind 127.0.0.1 / ::1 (TASK-084)"
                        .into(),
                ));
            }
        }
        if cfg.ipfs.live {
            let url = cfg.ipfs.api_url.trim();
            if url.is_empty()
                || !(url.starts_with("http://") || url.starts_with("https://"))
            {
                return Err(ConfigError::Invalid(
                    "ipfs.live=true requires ipfs.api_url http(s) base (or SOVEREIGN_IPFS_API)"
                        .into(),
                ));
            }
        }
        Ok(cfg)
    }

    /// Open configured IPFS backend (stub or live Kubo). Never logs ciphertext.
    pub fn ipfs_store(&self) -> Result<sovereign_storage::IpfsStore, ConfigError> {
        if self.ipfs.live {
            sovereign_storage::IpfsStore::live(self.ipfs.api_url.trim()).map_err(|_| {
                ConfigError::Invalid("invalid ipfs.api_url for live backend".into())
            })
        } else {
            Ok(sovereign_storage::IpfsStore::stub())
        }
    }

    /// Decode SQLCipher / column-seal key (32 bytes). Never log the result.
    pub fn db_key(&self) -> [u8; 32] {
        let v = hex::decode(&self.node.db_key_hex).expect("validated");
        let mut out = [0u8; 32];
        out.copy_from_slice(&v);
        out
    }

    /// Whether gRPC should serve with tonic TLS (certs present or required).
    pub fn grpc_tls_enabled(&self) -> bool {
        self.node.grpc_tls.require
            || (!self.node.grpc_tls.cert_path.as_os_str().is_empty()
                && !self.node.grpc_tls.key_path.as_os_str().is_empty())
    }

    /// Whether mTLS client CA is configured (TASK-083).
    pub fn grpc_mtls_enabled(&self) -> bool {
        self.grpc_tls_enabled()
            && !self.node.grpc_tls.client_ca_path.as_os_str().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn loads_default_toml_and_autogens_id() {
        let dir = env::temp_dir().join(format!("sov-cfg-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "auto-generate"
bind_address = "127.0.0.1:0"
data_dir = "/tmp/sov-test"
lab = true
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let cfg = Config::load(&path).unwrap();
        assert_ne!(cfg.node.id, "auto-generate");
        assert_eq!(cfg.swarm.rotation_hours, 24);
        assert_eq!(cfg.db_key().len(), 32);
        assert!(cfg.node.lab);
        assert!(!cfg.grpc_tls_enabled());
        assert!(!cfg.ipfs.live);
        assert!(matches!(
            cfg.ipfs_store().unwrap(),
            sovereign_storage::IpfsStore::Stub(_)
        ));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn refuses_lab_sample_key_outside_lab_profile() {
        let dir = env::temp_dir().join(format!("sov-cfg-labkey-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "0.0.0.0:8443"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err().to_string();
        assert!(err.contains("refusing documented lab SQLCipher key"));
        assert!(err.contains("SOVEREIGN_DB_KEY_HEX"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn non_lab_accepts_unique_db_key() {
        let dir = env::temp_dir().join(format!("sov-cfg-uniqkey-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "0.0.0.0:8443"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
[node.capability_auth]
require = true
[http]
tls_terminated = true
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let cfg = Config::load(&path).unwrap();
        assert!(!cfg.node.lab);
        assert!(cfg.node.capability_auth.require);
        assert!(cfg.http.tls_terminated);
        assert!(!cfg.federation.enabled);
        assert_eq!(cfg.db_key().len(), 32);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn non_lab_public_rest_without_tls_terminated_fails() {
        let dir = env::temp_dir().join(format!("sov-cfg-rest-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "0.0.0.0:8443"
grpc_address = "127.0.0.1:8444"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
[node.capability_auth]
require = true
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err().to_string();
        assert!(err.contains("tls_terminated") || err.contains("TLS"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn non_lab_public_grpc_without_require_fails() {
        let dir = env::temp_dir().join(format!("sov-cfg-grpcpub-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "127.0.0.1:8443"
grpc_address = "0.0.0.0:8444"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
[node.capability_auth]
require = true
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err().to_string();
        assert!(err.contains("grpc_tls.require") || err.contains("mTLS"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn non_lab_without_capability_auth_fails_closed() {
        let dir = env::temp_dir().join(format!("sov-cfg-authfail-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "0.0.0.0:8443"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err().to_string();
        assert!(err.contains("capability_auth.require"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn live_ipfs_requires_api_url() {
        let dir = env::temp_dir().join(format!("sov-cfg-ipfs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "127.0.0.1:0"
data_dir = "/tmp/sov-test"
lab = true
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[swarm]
assignment = "hash-based"
rotation_hours = 24
[ipfs]
live = true
api_url = ""
"#
        )
        .unwrap();
        assert!(Config::load(&path).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn federation_peers_env_override() {
        let dir = env::temp_dir().join(format!("sov-cfg-fed-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "127.0.0.1:0"
data_dir = "/tmp/sov-test"
lab = true
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[swarm]
assignment = "hash-based"
rotation_hours = 24
[federation]
enabled = true
peers = []
"#
        )
        .unwrap();
        env::set_var(
            "SOVEREIGN_FEDERATION_PEERS",
            "https://peer.example:8443,http://127.0.0.1:9",
        );
        let cfg = Config::load(&path).unwrap();
        env::remove_var("SOVEREIGN_FEDERATION_PEERS");
        assert_eq!(cfg.federation.peers.len(), 2);
        assert!(cfg.federation.peers[0].starts_with("https://"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn require_tls_without_certs_fails() {
        let dir = env::temp_dir().join(format!("sov-cfg-tls-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "127.0.0.1:0"
data_dir = "/tmp/sov-test"
lab = true
db_key_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
[node.grpc_tls]
require = true
cert_path = "/no/such/cert.pem"
key_path = "/no/such/key.pem"
client_ca_path = "/no/such/ca.pem"
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        assert!(Config::load(&path).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn non_lab_cleartext_non_loopback_grpc_fails() {
        let dir = env::temp_dir().join(format!("sov-cfg-mtls-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cfg.toml");
        let mut f = fs::File::create(&path).unwrap();
        // Unique key so TASK-104 sample-key check does not fire; capability_auth required.
        write!(
            f,
            r#"
[node]
id = "n1"
bind_address = "127.0.0.1:0"
grpc_address = "0.0.0.0:8444"
data_dir = "/tmp/sov-test"
lab = false
db_key_hex = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
[node.capability_auth]
require = true
[swarm]
assignment = "hash-based"
rotation_hours = 24
"#
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("loopback") || msg.contains("mTLS") || msg.contains("client_ca"),
            "unexpected: {msg}"
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn federation_lab_toml_loads() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for name in ["federation-lab-node-a.toml", "federation-lab-node-b.toml"] {
            let path = root.join("config").join(name);
            let cfg = Config::load(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(cfg.federation.enabled);
            assert!(!cfg.federation.peer_keys.is_empty());
            assert!(!cfg.federation.signing_key_hex.is_empty());
        }
    }

    #[test]
    fn addr_is_loopback_detects_localhost() {
        assert!(addr_is_loopback("127.0.0.1:8444"));
        assert!(addr_is_loopback("localhost:8444"));
        assert!(!addr_is_loopback("0.0.0.0:8444"));
    }
}
