//! Integration tests for TASK-082 rate / PoW / caps.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use crate::abuse::solve_store_pow;
use crate::config::{
    AbuseConfig, CapabilityAuthConfig, Config, FederationConfig, GrpcTlsConfig, HttpConfig,
    IpfsConfig, NodeConfig, SwarmConfig,
};
use crate::db::Db;
use crate::nonce_cache::NonceCache;
use crate::push::PushDirectory;
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Arc;

fn router_with_abuse(abuse: AbuseConfig) -> axum::Router {
    let key = [31u8; 32];
    let db = Db::open_memory(key).expect("db");
    let config = Config {
        node: NodeConfig {
            id: "abuse-test".into(),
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
        abuse,
        http: HttpConfig::default(),
    };
    let state = AppState {
        config: Arc::new(config),
        db,
        push: Arc::new(PushDirectory::default()),
        nonce_cache: Arc::new(NonceCache::default()),
    };
    crate::api::router(state)
}

#[tokio::test]
async fn store_without_pow_rejects() {
    let app = router_with_abuse(AbuseConfig::default());
    let body = serde_json::json!({
        "message_id": "m1",
        "swarm_id": "s1",
        "ciphertext_hex": hex::encode(b"hi"),
        "ttl_secs": 120,
    })
    .to_string();
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/messages")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn store_with_pow_ok_and_oversize_ttl_rejects() {
    let app = router_with_abuse(AbuseConfig::default());
    let ct = hex::encode(b"hi");
    let diff = 100u32;
    let nonce = solve_store_pow("m1", "s1", &ct, diff).unwrap();
    let ok = serde_json::json!({
        "message_id": "m1",
        "swarm_id": "s1",
        "ciphertext_hex": ct,
        "ttl_secs": 120,
        "pow_nonce": nonce,
        "pow_difficulty": diff,
    })
    .to_string();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/messages")
                .header("content-type", "application/json")
                .body(Body::from(ok))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);

    let bad_ttl = serde_json::json!({
        "message_id": "m2",
        "swarm_id": "s1",
        "ciphertext_hex": hex::encode(b"x"),
        "ttl_secs": 1,
        "pow_nonce": 0,
        "pow_difficulty": 100,
    })
    .to_string();
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/messages")
                .header("content-type", "application/json")
                .body(Body::from(bad_ttl))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn message_rate_limit_429() {
    let mut abuse = AbuseConfig::default();
    abuse.message_rate_per_min = 2;
    abuse.pow_required = false;
    let app = router_with_abuse(abuse);
    for i in 0..2 {
        let body = serde_json::json!({
            "message_id": format!("m{i}"),
            "swarm_id": "s",
            "ciphertext_hex": hex::encode(b"x"),
            "ttl_secs": 120,
        })
        .to_string();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/messages")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
    }
    let body = serde_json::json!({
        "message_id": "m-overflow",
        "swarm_id": "s",
        "ciphertext_hex": hex::encode(b"x"),
        "ttl_secs": 120,
    })
    .to_string();
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/messages")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn push_capacity_507() {
    use crate::api::capability_auth::unix_now;
    use crate::api::push::sign_register;
    use sovereign_crypto::Identity;

    let mut abuse = AbuseConfig::default();
    abuse.push_max_entries = 1;
    let app = router_with_abuse(abuse);
    let id = Identity::generate().unwrap();
    let ts = unix_now().to_string();
    let sig1 = sign_register(&id, "d1", "tok1", "mock", &ts, "n1");
    let a = serde_json::json!({
        "device_id": "d1",
        "push_token": "tok1",
        "owner_public_id": id.public_id(),
        "timestamp": ts,
        "nonce": "n1",
        "signature": sig1,
    })
    .to_string();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/devices/push")
                .header("content-type", "application/json")
                .body(Body::from(a))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let ts2 = unix_now().to_string();
    let sig2 = sign_register(&id, "d2", "tok2", "mock", &ts2, "n2");
    let b = serde_json::json!({
        "device_id": "d2",
        "push_token": "tok2",
        "owner_public_id": id.public_id(),
        "timestamp": ts2,
        "nonce": "n2",
        "signature": sig2,
    })
    .to_string();
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/devices/push")
                .header("content-type", "application/json")
                .body(Body::from(b))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::INSUFFICIENT_STORAGE);
}
