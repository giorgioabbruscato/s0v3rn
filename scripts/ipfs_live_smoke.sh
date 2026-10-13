#!/usr/bin/env bash
# FEAT-049: start local Kubo (compose) and run live IPFS integration test.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
API="${SOVEREIGN_IPFS_API:-http://127.0.0.1:5001}"

if ! curl -sf -X POST --max-time 2 "${API}/api/v0/id" >/dev/null; then
  if ! command -v docker >/dev/null 2>&1; then
    echo "error: no Kubo at ${API} and docker not available" >&2
    exit 1
  fi
  echo "==> starting docker-compose.ipfs.yml"
  docker compose -f docker-compose.ipfs.yml up -d
  for i in $(seq 1 60); do
    if curl -sf -X POST --max-time 2 "${API}/api/v0/id" >/dev/null; then
      break
    fi
    sleep 1
  done
fi

if ! curl -sf -X POST --max-time 2 "${API}/api/v0/id" >/dev/null; then
  echo "error: Kubo API still unreachable at ${API}" >&2
  exit 1
fi

export SOVEREIGN_IPFS_API="$API"
echo "==> cargo test -p sovereign-storage --test live_ipfs"
cargo test -p sovereign-storage --test live_ipfs -- --nocapture
echo "OK: live IPFS Large-tier put/get smoke"
