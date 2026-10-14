#!/usr/bin/env bash
# FEAT-057: desktop identity + local-node chat smoke (no Tauri WebView required).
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

echo "==> cargo test -p sovereign-desktop"
cargo test -p sovereign-desktop --quiet

if ! curl -sf --max-time 2 "${BASE}/health" >/dev/null; then
  echo "==> starting temporary sovereign-node on 127.0.0.1:18443"
  TMPDIR_NODE="$(mktemp -d)"
  KEY="0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  cat >"${TMPDIR_NODE}/cfg.toml" <<EOF
[node]
id = "desk-smoke"
bind_address = "127.0.0.1:18443"
grpc_address = "127.0.0.1:18445"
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

export SOVEREIGN_NODE_URL="$BASE"
echo "==> sovereign-desktop-smoke"
cargo run -q -p sovereign-desktop --bin sovereign-desktop-smoke
echo "OK: FEAT-057/076/069 headless desktop smoke (Wave A shell). GUI: ./scripts/tauri_build.sh"
