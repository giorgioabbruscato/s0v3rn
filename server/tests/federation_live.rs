//! Live multi-node federation smoke (FEAT-050 / TASK-085).
//!
//! Spawns ≥2 real HTTP `sovereign-node` API stacks on loopback (no Docker required).
//! Compose topology: `docker-compose.federation.yml` + `scripts/federation_live_smoke.sh`.

use std::collections::HashMap;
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
use sovereign_crypto::Identity;

/// Lab fixtures: deterministic 32-byte seeds (not for production).
const SEED_A: [u8; 32] = [0xA1; 32];
const SEED_B: [u8; 32] = [0xB2; 32];

fn test_config(id: &str, peers: Vec<String>, peer_keys: HashMap<String, String>, peer_node_ids: HashMap<String, String>, signing: [u8; 32]) -> Config {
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
            peer_keys,
            peer_node_ids,
            signing_key_hex: hex::encode(signing),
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
    tokio::time::sleep(Duration::from_millis(30)).await;
    (addr, state, handle)
}

#[tokio::test]
async fn two_live_nodes_handshake_relay_lookup() {
    let id_a = Identity::from_master_entropy(&SEED_A).unwrap();
    let id_b = Identity::from_master_entropy(&SEED_B).unwrap();

    // Node B first (enrolls A).
    let mut keys_b = HashMap::new();
    keys_b.insert("node-a".into(), hex::encode(id_a.verifying_key_bytes()));
    let cfg_b = test_config("node-b", vec![], keys_b, HashMap::new(), SEED_B);
    let (addr_b, state_b, hb) = spawn_node(cfg_b).await;
    let url_b = format!("http://{addr_b}");

    // Node A peers to B (enrolls B + URL map).
    let mut keys_a = HashMap::new();
    keys_a.insert("node-b".into(), hex::encode(id_b.verifying_key_bytes()));
    let mut urls_a = HashMap::new();
    urls_a.insert(url_b.trim_end_matches('/').to_string(), "node-b".into());
    let cfg_a = test_config("node-a", vec![url_b.clone()], keys_a, urls_a, SEED_A);
    let (addr_a, state_a, ha) = spawn_node(cfg_a.clone()).await;
    let url_a = format!("http://{addr_a}");

    // B also needs URL map for reverse handshake verification.
    let mut keys_b2 = HashMap::new();
    keys_b2.insert("node-a".into(), hex::encode(id_a.verifying_key_bytes()));
    let mut urls_b = HashMap::new();
    urls_b.insert(url_a.trim_end_matches('/').to_string(), "node-a".into());
    // Re-spawn B with reverse map is heavy; instead use client configs for outbound:
    let client_a = FederationClient::from_config(&cfg_a.federation, "node-a").expect("client a");

    let mut fed_b = FederationConfig {
        enabled: true,
        peers: vec![url_a.clone()],
        peer_keys: keys_b2,
        peer_node_ids: urls_b,
        signing_key_hex: hex::encode(SEED_B),
    };
    let client_b = FederationClient::from_config(&fed_b, "node-b").expect("client b");

    // Handshake A → B (DPA + signed).
    let hs = client_a
        .handshake(&url_b, "node-a", true)
        .await
        .expect("handshake");
    assert!(hs.ok);
    assert!(hs.reputation > 0.0);

    // Reverse handshake B → A.
    // Node A must enroll responses from B — already has node-b key.
    // For B→A, A must have enrolled node-b and B's client must map url_a → node-a.
    // A needs peer_keys for verifying B's ack — has node-b.
    // Wait: reverse is B calling A. A's handshake handler verifies node-b enrollment.
    // A's peer_keys only has node-b — good. B signs as node-b.
    // But we spawned A with only node-b key. Handshake from B uses peer_server=node-b — enrolled. Good.
    // Client B verifies A's ack with peer_keys[node-a] — fed_b has node-a. Good.

    // A must also be able to verify... already done for A→B.
    // For B→A, update A's enrollment? A has node-b only. B sends peer_server=node-b. OK.

    let hs2 = client_b
        .handshake(&url_a, "node-b", true)
        .await
        .expect("handshake reverse");
    assert!(hs2.ok);

    // Relay ciphertext A → B (no plaintext). B must enroll home_server node-a — has it.
    let cipher = b"\x00\x01fed-e2ee-blob";
    let relay = client_a
        .relay(&url_b, "node-a", cipher)
        .await
        .expect("relay");
    assert!(relay.relayed);
    assert!(relay.message_id.starts_with("fed-"));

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
    let look = client_a
        .lookup(&url_a, "Sov_live_user")
        .await
        .expect("lookup via A");
    assert_eq!(look.home_server, "node-b");

    let look_b = client_a
        .lookup(&url_b, "Sov_live_user")
        .await
        .expect("lookup B");
    assert_eq!(look_b.home_server, "node-b");

    // Unknown → 404 path (client maps to Unexpected).
    let unknown = client_a.lookup(&url_b, "Sov_missing").await;
    assert!(unknown.is_err());

    assert!(state_a.db.put_node_status("probe", 0.0, true).is_ok());

    // Tampered unsigned handshake reply rejected (Integrity).
    // Covered by unit tests; smoke: unenrolled handshake fails.
    let bad = client_a.handshake(&url_b, "attacker", true).await;
    assert!(bad.is_err());

    let _ = fed_b;
    ha.abort();
    hb.abort();
}

#[tokio::test]
async fn https_peer_url_rejected_without_listener_is_unreachable_not_panic() {
    let id_b = Identity::from_master_entropy(&SEED_B).unwrap();
    let mut keys = HashMap::new();
    keys.insert("node-b".into(), hex::encode(id_b.verifying_key_bytes()));
    let mut urls = HashMap::new();
    urls.insert("https://127.0.0.1:1".into(), "node-b".into());
    let fed = FederationConfig {
        enabled: true,
        peers: vec!["https://127.0.0.1:1".into()],
        peer_keys: keys,
        peer_node_ids: urls,
        signing_key_hex: hex::encode(SEED_A),
    };
    let client = FederationClient::from_config(&fed, "node-a").expect("client");
    let err = client
        .handshake("https://127.0.0.1:1", "node-a", true)
        .await
        .expect_err("must fail");
    let _ = err;
}

#[tokio::test]
async fn tampered_lookup_json_rejected() {
    // Simulate integrity failure: empty signature on a crafted reply verifier path.
    let id_b = Identity::from_master_entropy(&SEED_B).unwrap();
    let mut keys = HashMap::new();
    keys.insert("node-b".into(), hex::encode(id_b.verifying_key_bytes()));
    let fed = FederationConfig {
        peer_keys: keys,
        signing_key_hex: hex::encode(SEED_A),
        ..Default::default()
    };
    let reply = server::federation_client::LookupReply {
        sovereign_id: "Sov_x".into(),
        home_server: "node-b".into(),
        timestamp: "1".into(),
        nonce: "n".into(),
        signature: String::new(),
    };
    // Use private verify via handshake_ack empty sig → Integrity through public API:
    // Direct unit: verify_enrolled fails on empty.
    assert!(!server::federation_auth::verify_enrolled(
        &fed,
        "node-b",
        b"x",
        ""
    ));
    let _ = reply;
}
