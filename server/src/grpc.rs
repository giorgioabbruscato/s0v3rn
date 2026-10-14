//! Node-to-node gRPC service (Tonic) with TLS 1.3 and optional mTLS (FEAT-048 / TASK-083).
//!
//! Production path: tonic-native TLS via rustls (`ServerTlsConfig` + PEM identity + pinned
//! client CA). When `grpc_tls.require=true`, mutual TLS is mandatory. Cleartext / non-mTLS
//! is lab/loopback only — never recommend on public interfaces.
//!
//! `ReportNodeStatus` binds `node_id` to the mTLS peer identity (cert SAN DNS or CN).

use std::net::SocketAddr;
use std::path::Path;

use tonic::transport::{Certificate, Identity, Server, ServerTlsConfig};
use tonic::transport::server::{TcpConnectInfo, TlsConnectInfo};
use tonic::{Request, Response, Status};
use x509_parser::prelude::*;

use crate::state::AppState;

pub mod proto {
    tonic::include_proto!("sovereign.node");
}

use proto::node_service_server::{NodeService, NodeServiceServer};
use proto::*;

/// PEM material for tonic TLS (never log key bytes).
#[derive(Clone)]
pub struct GrpcTlsMaterial {
    /// Server certificate PEM.
    pub cert_pem: Vec<u8>,
    /// Server private key PEM.
    pub key_pem: Vec<u8>,
    /// Client CA PEM for mTLS (TASK-083). When `Some`, client certs are required.
    pub client_ca_pem: Option<Vec<u8>>,
}

impl GrpcTlsMaterial {
    /// Load server PEMs (and optional client CA) from disk.
    ///
    /// # Errors
    ///
    /// Returns I/O errors if paths are unreadable. Does not log file contents.
    ///
    /// # Security
    ///
    /// Private key bytes are held in memory only; never logged.
    pub fn from_paths(
        cert_path: &Path,
        key_path: &Path,
        client_ca_path: Option<&Path>,
    ) -> std::io::Result<Self> {
        let client_ca_pem = match client_ca_path {
            Some(p) if !p.as_os_str().is_empty() => Some(std::fs::read(p)?),
            _ => None,
        };
        Ok(Self {
            cert_pem: std::fs::read(cert_path)?,
            key_pem: std::fs::read(key_path)?,
            client_ca_pem,
        })
    }
}

/// Map DB / internal errors to opaque gRPC statuses (TASK-083 / API8).
fn opaque_internal(e: impl std::fmt::Display) -> Status {
    tracing::error!(error = %e, "gRPC internal error");
    Status::internal("internal error")
}

/// Clamp reputation to \[0.0, 1.0\] server-side.
fn clamp_reputation(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    v.clamp(0.0, 1.0)
}

/// Extract peer identity strings from an X.509 leaf (SAN DNS + CN).
///
/// # Examples
///
/// ```ignore
/// let ids = peer_identities_from_der(&der)?;
/// assert!(ids.iter().any(|i| i == "node-alice"));
/// ```
fn peer_identities_from_der(der: &[u8]) -> Result<Vec<String>, Status> {
    let (_, cert) = X509Certificate::from_der(der)
        .map_err(|_| Status::unauthenticated("invalid client certificate"))?;
    let mut ids = Vec::new();
    if let Ok(Some(san)) = cert.subject_alternative_name() {
        for name in &san.value.general_names {
            if let GeneralName::DNSName(s) = name {
                ids.push((*s).to_string());
            }
        }
    }
    for attr in cert.subject().iter_common_name() {
        if let Ok(s) = attr.as_str() {
            ids.push(s.to_string());
        }
    }
    if ids.is_empty() {
        return Err(Status::unauthenticated("client certificate has no usable identity"));
    }
    Ok(ids)
}

/// Peer node identities from mTLS `TlsConnectInfo`, if a client cert was presented.
///
/// Server-TLS-only (lab) connections have `TlsConnectInfo` but no peer certs — returns `Ok(None)`
/// so RPC identity binding is skipped. Production mTLS rejects missing client certs at handshake.
fn peer_identities_from_request<T>(request: &Request<T>) -> Result<Option<Vec<String>>, Status> {
    let Some(info) = request.extensions().get::<TlsConnectInfo<TcpConnectInfo>>() else {
        return Ok(None);
    };
    let Some(certs) = info.peer_certs() else {
        return Ok(None);
    };
    let Some(leaf) = certs.first() else {
        return Ok(None);
    };
    Ok(Some(peer_identities_from_der(leaf.as_ref())?))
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
            .map_err(opaque_internal)?;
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
        // TASK-083: when mTLS peer certs are present, node_id must match SAN/CN.
        if let Some(ids) = peer_identities_from_request(&request)? {
            let st = request.get_ref();
            let claimed = String::from_utf8_lossy(&st.node_id);
            if !ids.iter().any(|i| i == claimed.as_ref()) {
                tracing::warn!(claimed = %claimed, "ReportNodeStatus spoofed node_id");
                return Err(Status::permission_denied("node_id does not match peer certificate"));
            }
        }
        let st = request.into_inner();
        let id = String::from_utf8_lossy(&st.node_id).to_string();
        if id.is_empty() {
            return Err(Status::invalid_argument("node_id required"));
        }
        let reputation = clamp_reputation(st.reputation);
        self.state
            .db
            .put_node_status(&id, reputation, st.available)
            .map_err(opaque_internal)?;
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
/// When `tls.client_ca_pem` is set, **mutual TLS** is required (client cert must chain to
/// the pinned CA). rustls negotiates **TLS 1.3** (may offer 1.2 depending on defaults).
///
/// # Errors
///
/// Propagates tonic transport / TLS config errors. Private key material is never logged.
///
/// # Security
///
/// Production: `grpc_tls.require=true` + client CA. Cleartext is loopback/lab only.
pub async fn serve(
    state: AppState,
    addr: SocketAddr,
    tls: Option<GrpcTlsMaterial>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let svc = NodeServiceServer::new(NodeSvc::new(state));
    let mut builder = Server::builder();
    if let Some(mat) = tls {
        let identity = Identity::from_pem(mat.cert_pem, mat.key_pem);
        let mut tls_cfg = ServerTlsConfig::new().identity(identity);
        if let Some(ca_pem) = mat.client_ca_pem {
            let ca = Certificate::from_pem(ca_pem);
            tls_cfg = tls_cfg
                .client_ca_root(ca)
                .client_auth_optional(false);
            tracing::info!(%addr, "gRPC listening with mTLS (rustls; client cert required)");
        } else {
            tracing::warn!(
                %addr,
                "gRPC TLS without client CA — lab/loopback only; set client_ca_path for mTLS"
            );
        }
        builder = builder.tls_config(tls_cfg)?;
    } else {
        tracing::warn!(
            %addr,
            "gRPC plaintext — lab/loopback only; set grpc_tls.require + certs + client_ca for production"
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
    use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair};
    use std::net::SocketAddr;
    use std::sync::Arc;
    use tonic::transport::{Certificate, Channel, ClientTlsConfig, Identity};

    struct LabBundle {
        ca_pem: String,
        server_cert_pem: String,
        server_key_pem: String,
        client_cert_pem: String,
        client_key_pem: String,
        node_id: String,
    }

    fn lab_mtls_bundle(node_id: &str) -> LabBundle {
        let ca_key = KeyPair::generate().unwrap();
        let mut ca_params = CertificateParams::new(vec!["sovereign-lab-ca".into()]).unwrap();
        ca_params
            .distinguished_name
            .push(DnType::CommonName, "sovereign-lab-ca");
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca_cert = ca_params.self_signed(&ca_key).unwrap();

        let server_key = KeyPair::generate().unwrap();
        let mut server_params = CertificateParams::new(vec!["localhost".into()]).unwrap();
        server_params
            .distinguished_name
            .push(DnType::CommonName, "localhost");
        let server_cert = server_params
            .signed_by(&server_key, &ca_cert, &ca_key)
            .unwrap();

        let client_key = KeyPair::generate().unwrap();
        let mut client_params = CertificateParams::new(vec![node_id.into()]).unwrap();
        client_params
            .distinguished_name
            .push(DnType::CommonName, node_id);
        let client_cert = client_params
            .signed_by(&client_key, &ca_cert, &ca_key)
            .unwrap();

        LabBundle {
            ca_pem: ca_cert.pem(),
            server_cert_pem: server_cert.pem(),
            server_key_pem: server_key.serialize_pem(),
            client_cert_pem: client_cert.pem(),
            client_key_pem: client_key.serialize_pem(),
            node_id: node_id.into(),
        }
    }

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
            ..Default::default()
        },
            ipfs: crate::config::IpfsConfig::default(),
            abuse: crate::config::AbuseConfig::default(),
            http: crate::config::HttpConfig::default(),
        };
        AppState {
            config: Arc::new(config),
            db,
            push: Arc::new(crate::push::PushDirectory::default()),
            nonce_cache: Arc::new(crate::nonce_cache::NonceCache::default()),
        }
    }

    async fn bind_ephemeral() -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        addr
    }

    #[tokio::test]
    async fn tls_handshake_and_rpc_smoke() {
        // Backward-compatible server-TLS-only (no client CA) for lab smoke.
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert_pem = cert.cert.pem();
        let key_pem = cert.key_pair.serialize_pem();

        let addr = bind_ephemeral().await;
        let state = test_state();
        let tls = GrpcTlsMaterial {
            cert_pem: cert_pem.as_bytes().to_vec(),
            key_pem: key_pem.as_bytes().to_vec(),
            client_ca_pem: None,
        };
        let server = tokio::spawn(async move {
            serve(state, addr, Some(tls)).await.unwrap();
        });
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

    #[tokio::test]
    async fn mtls_rejects_client_without_cert() {
        let bundle = lab_mtls_bundle("node-alice");
        let addr = bind_ephemeral().await;
        let state = test_state();
        let tls = GrpcTlsMaterial {
            cert_pem: bundle.server_cert_pem.as_bytes().to_vec(),
            key_pem: bundle.server_key_pem.as_bytes().to_vec(),
            client_ca_pem: Some(bundle.ca_pem.as_bytes().to_vec()),
        };
        let server = tokio::spawn(async move {
            serve(state, addr, Some(tls)).await.unwrap();
        });
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let ca = Certificate::from_pem(bundle.ca_pem.clone());
        let tls_cfg = ClientTlsConfig::new()
            .domain_name("localhost")
            .ca_certificate(ca);
        let err = Channel::from_shared(format!("https://{}", addr))
            .unwrap()
            .tls_config(tls_cfg)
            .unwrap()
            .connect()
            .await;
        // Handshake or first RPC fails without client cert under mTLS.
        if let Ok(channel) = err {
            let mut client = NodeServiceClient::new(channel);
            let rpc = client
                .report_node_status(NodeStatus {
                    node_id: b"node-alice".to_vec(),
                    reputation: 1.0,
                    available: true,
                })
                .await;
            assert!(rpc.is_err(), "mTLS must reject clients without cert");
        }

        server.abort();
    }

    #[tokio::test]
    async fn mtls_enrolled_client_ok_spoof_rejected() {
        let bundle = lab_mtls_bundle("node-alice");
        let addr = bind_ephemeral().await;
        let state = test_state();
        let tls = GrpcTlsMaterial {
            cert_pem: bundle.server_cert_pem.as_bytes().to_vec(),
            key_pem: bundle.server_key_pem.as_bytes().to_vec(),
            client_ca_pem: Some(bundle.ca_pem.as_bytes().to_vec()),
        };
        let server = tokio::spawn(async move {
            serve(state, addr, Some(tls)).await.unwrap();
        });
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let ca = Certificate::from_pem(bundle.ca_pem.clone());
        let identity =
            Identity::from_pem(bundle.client_cert_pem.clone(), bundle.client_key_pem.clone());
        let tls_cfg = ClientTlsConfig::new()
            .domain_name("localhost")
            .ca_certificate(ca)
            .identity(identity);
        let channel = Channel::from_shared(format!("https://{}", addr))
            .unwrap()
            .tls_config(tls_cfg)
            .unwrap()
            .connect()
            .await
            .expect("mTLS connect");

        let mut client = NodeServiceClient::new(channel);
        let ok = client
            .report_node_status(NodeStatus {
                node_id: bundle.node_id.as_bytes().to_vec(),
                reputation: 2.5, // clamped server-side
                available: true,
            })
            .await
            .expect("matching node_id");
        assert!(ok.into_inner().ok);

        let spoof = client
            .report_node_status(NodeStatus {
                node_id: b"node-eve".to_vec(),
                reputation: 1.0,
                available: true,
            })
            .await;
        assert!(spoof.is_err(), "spoofed node_id must be rejected");
        let status = spoof.unwrap_err();
        assert_eq!(status.code(), tonic::Code::PermissionDenied);

        server.abort();
    }

    #[test]
    fn clamp_reputation_bounds() {
        assert_eq!(clamp_reputation(1.5), 1.0);
        assert_eq!(clamp_reputation(-0.2), 0.0);
        assert_eq!(clamp_reputation(0.7), 0.7);
        assert_eq!(clamp_reputation(f64::NAN), 0.0);
    }

    #[test]
    fn peer_identities_from_lab_cert() {
        let bundle = lab_mtls_bundle("node-bob");
        let (_, pem) = x509_parser::pem::parse_x509_pem(bundle.client_cert_pem.as_bytes()).unwrap();
        let ids = peer_identities_from_der(&pem.contents).unwrap();
        assert!(ids.iter().any(|i| i == "node-bob"));
    }
}
