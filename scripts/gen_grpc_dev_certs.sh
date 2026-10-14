#!/usr/bin/env bash
# Generate lab gRPC TLS + mTLS certs (FEAT-048 / TASK-083).
# Not for production. Never commit real private keys.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/server/certs"
mkdir -p "$OUT"
if ! command -v openssl >/dev/null 2>&1; then
  echo "error: openssl required to generate lab certs" >&2
  exit 1
fi

# Lab CA (pinned as client_ca_path / SOVEREIGN_GRPC_TLS_CLIENT_CA)
openssl req -x509 -newkey rsa:2048 -nodes \
  -keyout "$OUT/ca.key" \
  -out "$OUT/ca.crt" \
  -days 30 \
  -subj "/CN=sovereign-lab-ca"

# Server cert (SAN localhost) signed by lab CA
openssl req -newkey rsa:2048 -nodes \
  -keyout "$OUT/server.key" \
  -out "$OUT/server.csr" \
  -subj "/CN=localhost"
openssl x509 -req -in "$OUT/server.csr" -CA "$OUT/ca.crt" -CAkey "$OUT/ca.key" \
  -CAcreateserial -out "$OUT/server.crt" -days 30 \
  -extfile <(printf "subjectAltName=DNS:localhost,IP:127.0.0.1")

# Client cert: SAN/CN = node id used in ReportNodeStatus
NODE_ID="${SOVEREIGN_GRPC_CLIENT_NODE_ID:-node-lab}"
openssl req -newkey rsa:2048 -nodes \
  -keyout "$OUT/client.key" \
  -out "$OUT/client.csr" \
  -subj "/CN=${NODE_ID}"
openssl x509 -req -in "$OUT/client.csr" -CA "$OUT/ca.crt" -CAkey "$OUT/ca.key" \
  -CAcreateserial -out "$OUT/client.crt" -days 30 \
  -extfile <(printf "subjectAltName=DNS:%s" "$NODE_ID")

rm -f "$OUT/server.csr" "$OUT/client.csr" "$OUT/ca.srl"
chmod 600 "$OUT/ca.key" "$OUT/server.key" "$OUT/client.key"
echo "Wrote lab CA/server/client PEMs under $OUT (client node id: $NODE_ID)"
echo "Smoke: cargo test -p server grpc::tls_tests -- --nocapture"
echo "Compose: SOVEREIGN_GRPC_TLS_CLIENT_CA=/certs/ca.crt"
