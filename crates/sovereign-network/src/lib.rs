//! Networking primitives for SovereignChat (onion routing, later swarm).
//!
//! # Security
//!
//! Onion packets are fixed-size. Hop secrets never appear in errors or logs.

#![deny(missing_docs)]

pub mod battery_profile;
pub mod cover;
mod error;
pub mod load_harness;
pub mod onion;
pub mod prekey_dir;
pub mod route;
pub mod storage;
pub mod swarm;
pub mod testnet;

pub use battery_profile::{
    packets_per_hour, profile_all_modes, profile_report_markdown, recommended_beta_policy,
    relative_energy, ModeBatteryProfile, PROFILE_MODES,
};
pub use cover::{CoverMode, CoverPolicy};
pub use error::NetworkError;
pub use load_harness::{
    percentile, LatencyStats, LoadBaselineReport, LoadConfig, SwarmFailureReport,
    DEFAULT_LOAD_ROUNDS, DEFAULT_PAYLOAD_LEN,
};
pub use onion::{peel_bytes, recover_payload, OnionPacket, ONION_HOPS, ONION_PACKET_SIZE};
pub use prekey_dir::PreKeyDirectory;
pub use route::{NodeDirectory, RelayNode, Route, MIN_REPUTATION};
pub use storage::{SwarmStore, StoredMessage, DEFAULT_MESSAGE_TTL};
pub use swarm::{rs_decode, rs_encode, Swarm, ROTATION_PERIOD, RS_DATA, SWARM_SIZE};
pub use testnet::{sample_rss_bytes, TestNetwork, TESTNET_NODES};
