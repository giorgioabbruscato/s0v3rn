#!/usr/bin/env bash
# FEAT-051: local-node 1:1 ciphertext chat smoke (no cloud).
# Requires a running sovereign-node or starts one briefly on loopback.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
BASE="${SOVEREIGN_NODE_URL:-http://127.0.0.1:18443}"
STARTED=0

cleanup() {
  if [[ "$STARTED" == "1" && -n "${NODE_PID:-}" ]]; then
    kill "$NODE_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT

if ! curl -sf --max-time 2 "${BASE}/health" >/dev/null; then
  echo "==> starting temporary sovereign-node on 127.0.0.1:18443"
  TMPDIR_NODE="$(mktemp -d)"
  KEY="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  cat >"${TMPDIR_NODE}/cfg.toml" <<EOF
[node]
id = "m5-smoke"
bind_address = "127.0.0.1:18443"
grpc_address = "127.0.0.1:18444"
data_dir = "${TMPDIR_NODE}/data"
lab = true
db_key_hex = "${KEY}"
[swarm]
assignment = "hash-based"
rotation_hours = 24
[federation]
enabled = false
EOF
  mkdir -p "${TMPDIR_NODE}/data"
  cargo build -p server --quiet
  SOVEREIGN_FEDERATION_ENABLED=false ./target/debug/sovereign-node "${TMPDIR_NODE}/cfg.toml" &
  NODE_PID=$!
  STARTED=1
  BASE="http://127.0.0.1:18443"
  for _ in $(seq 1 40); do
    curl -sf --max-time 1 "${BASE}/health" >/dev/null && break
    sleep 0.25
  done
fi

curl -sf "${BASE}/health" >/dev/null
CT="$(printf '\xee\x2e\x01\x02' | xxd -p -c 256)"
MID="m5-smoke-$(date +%s)"
curl -sf -X POST "${BASE}/api/v1/messages" \
  -H 'content-type: application/json' \
  -d "{\"message_id\":\"${MID}\",\"swarm_id\":\"m5-smoke-swarm\",\"ciphertext_hex\":\"${CT}\",\"ttl_secs\":60}" >/dev/null \
  || curl -sf -o /dev/null -w "%{http_code}" -X POST "${BASE}/api/v1/messages" \
       -H 'content-type: application/json' \
       -d "{\"message_id\":\"${MID}\",\"swarm_id\":\"m5-smoke-swarm\",\"ciphertext_hex\":\"${CT}\",\"ttl_secs\":60}" | grep -E '201|200' >/dev/null

BODY="$(curl -sf "${BASE}/api/v1/messages/by-swarm/m5-smoke-swarm")"
echo "$BODY" | grep -q "$CT"
echo "OK: FEAT-051 chat smoke send+receive ciphertext via ${BASE}"
