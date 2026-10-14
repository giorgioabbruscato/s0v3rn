//! SovereignChat node library surface (REST + gRPC + federation).
//!
//! The `sovereign-node` binary is a thin `main` over this crate.

#![allow(missing_docs)]

pub mod abuse;
pub mod access_log;
pub mod api;
pub mod config;
pub mod db;
pub mod federation_auth;
pub mod federation_client;
pub mod grpc;
pub mod nonce_cache;
pub mod push;
pub mod state;
