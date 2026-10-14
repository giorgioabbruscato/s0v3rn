//! Node-to-node gRPC service (Tonic) with optional TLS 1.3 (FEAT-048).
//!
//! Production path: tonic-native TLS via rustls (`ServerTlsConfig` + PEM identity).
//! Cleartext is for loopback/dev only — never recommend on public interfaces.

use std::net::SocketAddr;
use std::path::Path;

use tonic::transport::{Identity, Server, ServerTlsConfig};
use tonic::{Request, Response, Status};

use crate::state::AppState;

pub mod proto {
    tonic::include_proto!("sovereign.node");
}

use proto::node_service_server::{NodeService, NodeServiceServer};
use proto::*;

/// PEM material for tonic TLS (never log key bytes).
#[derive(Clone)]
pub struct GrpcTlsMaterial {
    /// Certificate PEM.
    pub cert_pem: Vec<u8>,
    /// Private key PEM.
    pub key_pem: Vec<u8>,
}

impl GrpcTlsMaterial {
    /// Load PEMs from disk.
    ///
    /// # Errors
    ///
    /// Returns I/O errors if paths are unreadable. Does not log file contents.
    pub fn from_paths(cert_path: &Path, key_path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            cert_pem: std::fs::read(cert_path)?,
            key_pem: std::fs::read(key_path)?,
        })
    }
}

/// gRPC service implementation.
pub struct NodeSvc {
    state: AppState,
}

impl NodeSvc {
    /// Construct from app state.
    pub fn new(state: AppState) -> Self {
        Self { state }
    }
}

#[tonic::async_trait]
impl NodeService for NodeSvc {
    async fn route_message(
        &self,
        request: Request<OnionPacket>,
    ) -> Result<Response<RouteResponse>, Status> {
        let pkt = request.into_inner();
        let max = self.state.config.abuse.ciphertext_max_bytes.max(1);
        if pkt.packet.is_empty() || pkt.packet.len() > max {
            return Ok(Response::new(RouteResponse {
                accepted: false,
                error: "invalid packet".into(),
            }));
        }
        let peer = crate::abuse::peer_fingerprint(None, "grpc-route");
        if crate::abuse::check_rate(
            &self.state,
            "grpc_route",
            &peer,
            self.state.config.abuse.grpc_route_rate_per_min,
        )
        .is_err()
        {
            return Ok(Response::new(RouteResponse {
                accepted: false,
                error: "rate limited".into(),
            }));
        }
        // Persist as opaque blob for offline delivery simulation.
        let id = format!("onion-{}", hex::encode(&pkt.packet[..8.min(pkt.packet.len())]));
        self.state
            .db
            .store_message(&id, "onion-route", &pkt.packet, 3600, "grpc-onion")
            .map_err(|e| Status::internal(e.to_string()))?;
        crate::access_log::audit("grpc/RouteMessage", "ok", &peer);
        Ok(Response::new(RouteResponse {
            accepted: true,
            error: String::new(),
        }))
    }

    async fn sync_swarm_state(
        &self,
        request: Request<SwarmStateRequest>,
    ) -> Result<Response<SwarmStateResponse>, Status> {
        let sid = String::from_utf8_lossy(&request.into_inner().sovereign_id).to_string();
        match self.state.db.get_swarm(&sid) {
            Ok((nodes_json, epoch)) => {
                let nodes: Vec<String> =
                    serde_json::from_str(&nodes_json).unwrap_or_default();
                Ok(Response::new(SwarmStateResponse {
                    node_ids: nodes.into_iter().map(|n| n.into_bytes()).collect(),
                    epoch,
                }))
            }
            Err(_) => Ok(Response::new(SwarmStateResponse {
                node_ids: vec![],
                epoch: 0,
            })),
        }
    }

    async fn report_node_status(
        &self,
        request: Request<NodeStatus>,
    ) -> Result<Response<StatusAck>, Status> {
        let st = request.into_inner();
        let id = String::from_utf8_lossy(&st.node_id).to_string();
        self.state
            .db
            .put_node_status(&id, st.reputation, st.available)
            .map_err(|e| Status::internal(e.to_string()))?;
        Ok(Response::new(StatusAck { ok: true }))
    }

    async fn request_pre_key(
        &self,
        request: Request<PreKeyRequest>,
    ) -> Result<Response<PreKeyResponse>, Status> {
        let sid = request.into_inner().sovereign_id;
        match self.state.db.get_prekeys(&sid) {
            Ok(bytes) => Ok(Response::new(PreKeyResponse {
                bundle_json: bytes,
                error: String::new(),
            })),
            Err(_) => Ok(Response::new(PreKeyResponse {
                bundle_json: vec![],
                error: "not found".into(),
            })),
        }
    }
}

/// Serve gRPC on `addr`, with tonic TLS when `tls` is `Some`.
///
/// rustls negotiates **TLS 1.3** (and may offer 1.2 depending on rustls defaults);
/// production deployments must not expose cleartext gRPC on public interfaces.
///
/// # Errors
///
/// Propagates tonic transport / TLS config errors. Private key material is never logged.
pub async fn serve(
    state: AppState,
    addr: SocketAddr,
    tls: Option<GrpcTlsMaterial>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let svc = NodeServiceServer::new(NodeSvc::new(state));
    let mut builder = Server::builder();
    if let Some(mat) = tls {
        let identity = Identity::from_pem(mat.cert_pem, mat.key_pem);
        builder = builder.tls_config(ServerTlsConfig::new().identity(identity))?;
        tracing::info!(%addr, "gRPC listening with TLS (rustls; TLS 1.3 capable)");
    } else {
        tracing::warn!(
            %addr,
            "gRPC plaintext — dev/loopback only; set grpc_tls.require + certs for production"
        );
    }
    builder.add_service(svc).serve(addr).await?;
    Ok(())
}

#[cfg(test)]
mod tls_tests {
    use super::*;
    use crate::config::{Config, FederationConfig, GrpcTlsConfig, NodeConfig, SwarmConfig};
    use crate::db::Db;
    use crate::grpc::proto::node_service_client::NodeServiceClient;
    use crate::grpc::proto::NodeStatus;
    use crate::state::AppState;
    use std::net::SocketAddr;
    use std::sync::Arc;
    use tonic::transport::{Certificate, Channel, ClientTlsConfig};

    fn test_state() -> AppState {
        let key = [11u8; 32];
        let db = Db::open_memory(key).expect("db");
        let config = Config {
            node: NodeConfig {
                id: "tls-test".into(),
                bind_address: "127.0.0.1:0".into(),
                grpc_address: "127.0.0.1:0".into(),
                data_dir: std::path::PathBuf::from("/tmp"),
                db_key_hex: hex::encode(key),
                lab: true,
                capability_auth: crate::config::CapabilityAuthConfig::default(),
                grpc_tls: GrpcTlsConfig::default(),
            },
            swarm: SwarmConfig {
                assignment: "hash-based".into(),
                rotation_hours: 24,
            },
            federation: FederationConfig {
                enabled: true,
                peers: vec![],
            },
            ipfs: crate::config::IpfsConfig::default(),
            abuse: crate::config::AbuseConfig::default(),
        };
        AppState {
            config: Arc::new(config),
            db,
            push: Arc::new(crate::push::PushDirectory::default()),
            nonce_cache: Arc::new(crate::nonce_cache::NonceCache::default()),
        }
    }

    #[tokio::test]
    async fn tls_handshake_and_rpc_smoke() {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert_pem = cert.cert.pem();
        let key_pem = cert.key_pair.serialize_pem();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);

        let state = test_state();
        let tls = GrpcTlsMaterial {
            cert_pem: cert_pem.as_bytes().to_vec(),
            key_pem: key_pem.as_bytes().to_vec(),
        };
        let serve_addr: SocketAddr = addr;
        let server = tokio::spawn(async move {
            serve(state, serve_addr, Some(tls)).await.unwrap();
        });

        // Brief wait for bind.
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let ca = Certificate::from_pem(cert_pem.clone());
        let tls_cfg = ClientTlsConfig::new()
            .domain_name("localhost")
            .ca_certificate(ca);
        let channel = Channel::from_shared(format!("https://{}", addr))
            .unwrap()
            .tls_config(tls_cfg)
            .unwrap()
            .connect()
            .await
            .expect("TLS connect");

        let mut client = NodeServiceClient::new(channel);
        let resp = client
            .report_node_status(NodeStatus {
                node_id: b"n1".to_vec(),
                reputation: 1.0,
                available: true,
            })
            .await
            .expect("rpc");
        assert!(resp.into_inner().ok);

        server.abort();
    }
}
