//! TASK-084: body limit, CORS allow-list, security headers.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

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

fn router_with_http(http: HttpConfig, body_limit: usize) -> axum::Router {
    let key = [41u8; 32];
    let mut abuse = AbuseConfig::default();
    abuse.body_limit_bytes = body_limit;
    abuse.pow_required = false;
    let config = Config {
        node: NodeConfig {
            id: "secure-defaults".into(),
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
        federation: FederationConfig::default(),
        ipfs: IpfsConfig::default(),
        abuse,
        http,
    };
    let state = AppState {
        config: Arc::new(config),
        db: Db::open_memory(key).expect("db"),
        push: Arc::new(PushDirectory::default()),
        nonce_cache: Arc::new(NonceCache::default()),
    };
    crate::api::router(state)
}

#[tokio::test]
async fn oversized_body_returns_413() {
    let app = router_with_http(HttpConfig::default(), 64);
    let body = "x".repeat(200);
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
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn evil_origin_not_reflected() {
    let http = HttpConfig {
        tls_terminated: false,
        cors_origins: vec!["https://app.example".into()],
    };
    let app = router_with_http(http, 65_536);
    let res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/health")
                .header("origin", "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let acao = res.headers().get("access-control-allow-origin");
    assert!(
        acao.is_none(),
        "must not reflect evil Origin, got {acao:?}"
    );
    assert_eq!(
        res.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );
    assert_eq!(res.headers().get("x-frame-options").unwrap(), "DENY");
}

#[tokio::test]
async fn allowlisted_origin_gets_acao() {
    let http = HttpConfig {
        tls_terminated: false,
        cors_origins: vec!["https://app.example".into()],
    };
    let app = router_with_http(http, 65_536);
    let res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/health")
                .header("origin", "https://app.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get("access-control-allow-origin").unwrap(),
        "https://app.example"
    );
}
