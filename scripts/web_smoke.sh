#!/usr/bin/env bash
# FEAT-058: build wasm, run web unit tests, chat smoke vs local node.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
chmod +x scripts/build_wasm.sh
./scripts/build_wasm.sh
cargo test -p sovereign-wasm --quiet

BASE="${SOVEREIGN_NODE_URL:-http://127.0.0.1:18443}"
STARTED=0
cleanup() {
  if [[ "$STARTED" == "1" && -n "${NODE_PID:-}" ]]; then
    kill "$NODE_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT

if ! curl -sf --max-time 2 "${BASE}/health" >/dev/null; then
  TMPDIR_NODE="$(mktemp -d)"
  KEY="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  cat >"${TMPDIR_NODE}/cfg.toml" <<EOF
[node]
id = "web-smoke"
bind_address = "127.0.0.1:18443"
grpc_address = "127.0.0.1:18446"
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
  ./target/debug/sovereign-node "${TMPDIR_NODE}/cfg.toml" &
  NODE_PID=$!
  STARTED=1
  for _ in $(seq 1 40); do
    curl -sf --max-time 1 "${BASE}/health" >/dev/null && break
    sleep 0.25
  done
fi

cd web
npm install --silent
npm test
export SOVEREIGN_NODE_URL="$BASE"
npm run smoke
echo "OK: FEAT-058 emergency web smoke complete"
