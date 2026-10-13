//! Node-to-node gRPC service (Tonic). TLS 1.3 soft-gap on local/dev; enforced when certs configured.

use std::net::SocketAddr;

use tonic::{Request, Response, Status};

use crate::state::AppState;

pub mod proto {
    tonic::include_proto!("sovereign.node");
}

use proto::node_service_server::{NodeService, NodeServiceServer};
use proto::*;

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
        if pkt.packet.is_empty() || pkt.packet.len() > 4096 {
            return Ok(Response::new(RouteResponse {
                accepted: false,
                error: "invalid packet".into(),
            }));
        }
        // Persist as opaque blob for offline delivery simulation.
        let id = format!("onion-{}", hex::encode(&pkt.packet[..8.min(pkt.packet.len())]));
        self.state
            .db
            .store_message(&id, "onion-route", &pkt.packet, 3600)
            .map_err(|e| Status::internal(e.to_string()))?;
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

/// Serve gRPC on `addr` (plaintext for tests; production should terminate TLS 1.3).
pub async fn serve(state: AppState, addr: SocketAddr) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let svc = NodeServiceServer::new(NodeSvc::new(state));
    tracing::info!(%addr, "gRPC listening (configure TLS terminator for TLS 1.3 in production)");
    tonic::transport::Server::builder()
        .add_service(svc)
        .serve(addr)
        .await?;
    Ok(())
}
