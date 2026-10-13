//! Node configuration (TOML + environment overrides).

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
}

fn default_grpc() -> String {
    "0.0.0.0:8444".into()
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
    /// Whether federation endpoints are enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl Default for FederationConfig {
    fn default() -> Self {
        Self { enabled: true }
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
        if let Ok(v) = env::var("SOVEREIGN_NODE_ID") {
            cfg.node.id = v;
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
        Ok(cfg)
    }

    /// Decode SQLCipher / column-seal key (32 bytes). Never log the result.
    pub fn db_key(&self) -> [u8; 32] {
        let v = hex::decode(&self.node.db_key_hex).expect("validated");
        let mut out = [0u8; 32];
        out.copy_from_slice(&v);
        out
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
        let _ = fs::remove_dir_all(dir);
    }
}
