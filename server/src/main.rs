//! SovereignChat self-hostable node binary.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use tracing_subscriber::EnvFilter;

use server::api;
use server::config::Config;
use server::db::Db;
use server::grpc::{self, GrpcTlsMaterial};
use server::push::PushDirectory;
use server::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let cfg_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("server/config/default.toml"));
    let config = Config::load(&cfg_path)?;
    let db = Db::open(&config.node.data_dir, config.db_key())?;
    let state = AppState {
        config: std::sync::Arc::new(config.clone()),
        db: db.clone(),
        push: std::sync::Arc::new(PushDirectory::default()),
        nonce_cache: std::sync::Arc::new(server::nonce_cache::NonceCache::default()),
    };

    // Hourly TTL + retention GC (messages/vaults + prekeys/OPKs/swarm/rate_limits; TASK-109).
    let db_cleanup = db.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            if let Ok(n) = db_cleanup.cleanup_expired() {
                tracing::info!(purged = n, "ttl cleanup");
            }
        }
    });

    let rest_addr: SocketAddr = config.node.bind_address.parse()?;
    let grpc_addr: SocketAddr = config.node.grpc_address.parse()?;
    let grpc_tls = if config.grpc_tls_enabled() {
        let ca = if config.grpc_mtls_enabled() {
            Some(config.node.grpc_tls.client_ca_path.as_path())
        } else {
            None
        };
        Some(GrpcTlsMaterial::from_paths(
            &config.node.grpc_tls.cert_path,
            &config.node.grpc_tls.key_path,
            ca,
        )?)
    } else {
        None
    };

    let app = api::router(state.clone());
    let rest = async move {
        let listener = tokio::net::TcpListener::bind(rest_addr).await?;
        tracing::info!(%rest_addr, "REST listening");
        axum::serve(listener, app).await?;
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
    };
    let grpc = async move { grpc::serve(state, grpc_addr, grpc_tls).await };

    tokio::try_join!(rest, grpc)?;
    Ok(())
}

/// Test helper: build router with in-memory DB.
#[cfg(test)]
pub fn test_app() -> (axum::Router, AppState) {
    use server::config::{
        CapabilityAuthConfig, FederationConfig, GrpcTlsConfig, IpfsConfig, NodeConfig, SwarmConfig,
    };

    let key = [9u8; 32];
    let db = Db::open_memory(key).expect("db");
    let config = Config {
        node: NodeConfig {
            id: "test-node".into(),
            bind_address: "127.0.0.1:0".into(),
            grpc_address: "127.0.0.1:0".into(),
            data_dir: PathBuf::from("/tmp"),
            db_key_hex: hex::encode(key),
            lab: true,
            capability_auth: CapabilityAuthConfig::default(),
            grpc_tls: GrpcTlsConfig::default(),
        },
        swarm: SwarmConfig {
            assignment: "hash-based".into(),
            rotation_hours: 24,
        },
        federation: FederationConfig {
            enabled: true,
            peers: vec![],
            ..Default::default()
        },
        ipfs: IpfsConfig::default(),
        abuse: server::config::AbuseConfig::default(),
        http: server::config::HttpConfig::default(),
    };
    let state = AppState {
        config: std::sync::Arc::new(config),
        db,
        push: std::sync::Arc::new(PushDirectory::default()),
        nonce_cache: std::sync::Arc::new(server::nonce_cache::NonceCache::default()),
    };
    (api::router(state.clone()), state)
}

/// Test helper: capability auth required (TASK-078).
#[cfg(test)]
pub fn test_app_auth_required() -> (axum::Router, AppState) {
    use server::config::{
        CapabilityAuthConfig, FederationConfig, GrpcTlsConfig, IpfsConfig, NodeConfig, SwarmConfig,
    };

    let key = [9u8; 32];
    let db = Db::open_memory(key).expect("db");
    let config = Config {
        node: NodeConfig {
            id: "test-node-auth".into(),
            bind_address: "127.0.0.1:0".into(),
            grpc_address: "127.0.0.1:0".into(),
            data_dir: PathBuf::from("/tmp"),
            db_key_hex: hex::encode(key),
            lab: true,
            capability_auth: CapabilityAuthConfig {
                require: true,
                max_skew_secs: 300,
            },
            grpc_tls: GrpcTlsConfig::default(),
        },
        swarm: SwarmConfig {
            assignment: "hash-based".into(),
            rotation_hours: 24,
        },
        federation: FederationConfig {
            enabled: true,
            peers: vec![],
            ..Default::default()
        },
        ipfs: IpfsConfig::default(),
        abuse: server::config::AbuseConfig::default(),
        http: server::config::HttpConfig::default(),
    };
    let state = AppState {
        config: std::sync::Arc::new(config),
        db,
        push: std::sync::Arc::new(PushDirectory::default()),
        nonce_cache: std::sync::Arc::new(server::nonce_cache::NonceCache::default()),
    };
    (api::router(state.clone()), state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_and_message_round_trip() {
        use server::api::capability_auth::{
            sign_capability, unix_now, HDR_CAPABILITY_ID, HDR_NONCE, HDR_SIGNATURE, HDR_TIMESTAMP,
        };
        use sovereign_crypto::Identity;

        let (app, _) = test_app_auth_required();
        let identity = Identity::generate().unwrap();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let ct_hex = hex::encode(b"cipher");
        let diff = 100u32;
        let pow_nonce =
            server::abuse::solve_store_pow("m1", "s1", &ct_hex, diff).expect("pow");
        let body = serde_json::json!({
            "message_id": "m1",
            "swarm_id": "s1",
            "ciphertext_hex": ct_hex,
            "owner_public_id": identity.public_id(),
            "ttl_secs": 60,
            "pow_nonce": pow_nonce,
            "pow_difficulty": diff,
        })
        .to_string();
        let ts = unix_now().to_string();
        let sig = sign_capability(
            &identity,
            "POST",
            "/api/v1/messages",
            body.as_bytes(),
            &ts,
            "n-msg-store",
        );
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/messages")
                    .header("content-type", "application/json")
                    .header(HDR_CAPABILITY_ID.as_str(), identity.public_id())
                    .header(HDR_TIMESTAMP.as_str(), &ts)
                    .header(HDR_NONCE.as_str(), "n-msg-store")
                    .header(HDR_SIGNATURE.as_str(), sig)
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let path = "/api/v1/messages/by-swarm/s1";
        let ts = unix_now().to_string();
        let sig = sign_capability(&identity, "GET", path, b"", &ts, "n-msg-get");
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(path)
                    .header(HDR_CAPABILITY_ID.as_str(), identity.public_id())
                    .header(HDR_TIMESTAMP.as_str(), &ts)
                    .header(HDR_NONCE.as_str(), "n-msg-get")
                    .header(HDR_SIGNATURE.as_str(), sig)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn prekeys_swarm_recovery_federation() {
        use server::api::prekeys::{bundle_hash_hex, canonical_upload_message};
        use sovereign_crypto::Identity;

        let (app, _) = test_app();
        let identity = Identity::generate().unwrap();
        let sid = identity.public_id().to_string();
        let bundle = serde_json::json!({
            "identity_key": hex::encode(identity.verifying_key_bytes()),
            "signed_pre_keys": [{"id":1}]
        });
        let hash = bundle_hash_hex(&bundle).unwrap();
        let msg = canonical_upload_message(&sid, &hash, None);
        let up = serde_json::json!({
            "sovereign_id": sid,
            "bundle": bundle,
            "signature": hex::encode(identity.sign(&msg)),
        });
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/prekeys/upload")
                    .header("content-type", "application/json")
                    .body(Body::from(up.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/prekeys/{sid}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let dir: Vec<_> = (0..8).map(|i| format!("n{i}")).collect();
        let rot = serde_json::json!({"sovereign_id": sid, "directory": dir});
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/swarm/rotate")
                    .header("content-type", "application/json")
                    .body(Body::from(rot.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let vault = serde_json::json!({
            "vault_id":"v1",
            "fragment_hex": hex::encode(b"share"),
            "guardian_token":"guardian-token-16b"
        });
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/recovery/vault")
                    .header("content-type", "application/json")
                    .body(Body::from(vault.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // TASK-085: random / unenrolled peer must not honor-system admit.
        let hs = serde_json::json!({"peer_server":"peer.example","dpa_accepted":true});
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/federation/v1/handshake")
                    .header("content-type", "application/json")
                    .body(Body::from(hs.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn capability_auth_rejects_unsigned_and_accepts_valid() {
        use server::api::capability_auth::{
            sign_capability, unix_now, HDR_CAPABILITY_ID, HDR_NONCE, HDR_SIGNATURE, HDR_TIMESTAMP,
        };
        use sovereign_crypto::Identity;

        let (app, _) = test_app_auth_required();
        let dir: Vec<_> = (0..8).map(|i| format!("n{i}")).collect();
        let identity = Identity::generate().unwrap();
        let rot = serde_json::json!({
            "sovereign_id": identity.public_id(),
            "directory": dir,
        });
        let body = rot.to_string();

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/swarm/rotate")
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let health = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);

        let ts = unix_now().to_string();
        let nonce = "integ-nonce-1";
        let sig = sign_capability(
            &identity,
            "POST",
            "/api/v1/swarm/rotate",
            body.as_bytes(),
            &ts,
            nonce,
        );
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/swarm/rotate")
                    .header("content-type", "application/json")
                    .header(HDR_CAPABILITY_ID.as_str(), identity.public_id())
                    .header(HDR_TIMESTAMP.as_str(), &ts)
                    .header(HDR_NONCE.as_str(), nonce)
                    .header(HDR_SIGNATURE.as_str(), &sig)
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let foreign = Identity::generate().unwrap();
        let dir2: Vec<_> = (0..8).map(|i| format!("m{i}")).collect();
        let rot2 = serde_json::json!({
            "sovereign_id": identity.public_id(),
            "directory": dir2,
        });
        let body2 = rot2.to_string();
        let ts2 = unix_now().to_string();
        let nonce2 = "integ-nonce-2";
        let sig2 = sign_capability(
            &foreign,
            "POST",
            "/api/v1/swarm/rotate",
            body2.as_bytes(),
            &ts2,
            nonce2,
        );
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/swarm/rotate")
                    .header("content-type", "application/json")
                    .header(HDR_CAPABILITY_ID.as_str(), foreign.public_id())
                    .header(HDR_TIMESTAMP.as_str(), &ts2)
                    .header(HDR_NONCE.as_str(), nonce2)
                    .header(HDR_SIGNATURE.as_str(), &sig2)
                    .body(Body::from(body2))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}
