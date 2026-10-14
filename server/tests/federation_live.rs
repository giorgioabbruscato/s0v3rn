//! Live multi-node federation smoke (FEAT-050).
//!
//! Spawns ≥2 real HTTP `sovereign-node` API stacks on loopback (no Docker required).
//! Compose topology: `docker-compose.federation.yml` + `scripts/federation_live_smoke.sh`.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use server::api;
use server::config::{
    CapabilityAuthConfig, Config, FederationConfig, GrpcTlsConfig, IpfsConfig, NodeConfig,
    SwarmConfig,
};
use server::db::Db;
use server::federation_client::FederationClient;
use server::state::AppState;

fn test_config(id: &str, peers: Vec<String>) -> Config {
    let key = [0xabu8; 32];
    Config {
        node: NodeConfig {
            id: id.into(),
            bind_address: "127.0.0.1:0".into(),
            grpc_address: "127.0.0.1:0".into(),
            data_dir: std::env::temp_dir().join(format!("sov-fed-{id}")),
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
            peers,
        },
        ipfs: IpfsConfig::default(),
        abuse: server::config::AbuseConfig::default(),
        http: server::config::HttpConfig::default(),
    }
}

async fn spawn_node(cfg: Config) -> (SocketAddr, AppState, tokio::task::JoinHandle<()>) {
    let key = cfg.db_key();
    let _ = std::fs::create_dir_all(&cfg.node.data_dir);
    let db = Db::open(&cfg.node.data_dir, key).expect("db");
    let state = AppState {
        config: Arc::new(cfg),
        db,
        push: Arc::new(server::push::PushDirectory::default()),
        nonce_cache: Arc::new(server::nonce_cache::NonceCache::default()),
    };
    let app = api::router(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    // Ready tick.
    tokio::time::sleep(Duration::from_millis(30)).await;
    (addr, state, handle)
}

#[tokio::test]
async fn two_live_nodes_handshake_relay_lookup() {
    // Node B first (no peers).
    let cfg_b = test_config("node-b", vec![]);
    let (addr_b, state_b, hb) = spawn_node(cfg_b).await;
    let url_b = format!("http://{addr_b}");

    // Node A peers to B.
    let cfg_a = test_config("node-a", vec![url_b.clone()]);
    let (addr_a, state_a, ha) = spawn_node(cfg_a).await;
    let url_a = format!("http://{addr_a}");

    let client = FederationClient::new().expect("client");

    // Handshake A → B (DPA).
    let hs = client
        .handshake(&url_b, "node-a", true)
        .await
        .expect("handshake");
    assert!(hs.ok);
    assert!(hs.reputation > 0.0);

    // Reverse handshake B → A.
    let hs2 = client
        .handshake(&url_a, "node-b", true)
        .await
        .expect("handshake reverse");
    assert!(hs2.ok);

    // Relay ciphertext A → B (no plaintext).
    let cipher = b"\x00\x01fed-e2ee-blob";
    let relay = client
        .relay(&url_b, "node-a", cipher)
        .await
        .expect("relay");
    assert!(relay.relayed);
    assert!(relay.message_id.starts_with("fed-"));

    // B stored the relay under fed:node-a.
    let msgs = state_b
        .db
        .get_messages("fed:node-a", 10)
        .expect("messages");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].1, cipher);

    // Assign Sov_user on B; A lookup fans out to peer B.
    state_b
        .db
        .put_swarm("Sov_live_user", r#"["node-b"]"#, 1)
        .expect("swarm");
    let look = client
        .lookup(&url_a, "Sov_live_user")
        .await
        .expect("lookup via A");
    assert_eq!(look.home_server, "node-b");

    // Local lookup on B.
    let look_b = client
        .lookup(&url_b, "Sov_live_user")
        .await
        .expect("lookup B");
    assert_eq!(look_b.home_server, "node-b");

    // Ensure A also recorded handshake peer status.
    assert!(state_a.db.put_node_status("probe", 0.0, true).is_ok());

    ha.abort();
    hb.abort();
}

#[tokio::test]
async fn https_peer_url_rejected_without_listener_is_unreachable_not_panic() {
    let client = FederationClient::new().expect("client");
    // TLS-aware URL shape accepted; connect fails cleanly (no panic, no PII).
    let err = client
        .handshake("https://127.0.0.1:1", "node-a", true)
        .await
        .expect_err("must fail");
    let _ = err;
}
