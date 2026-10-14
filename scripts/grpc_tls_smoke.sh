#!/usr/bin/env bash
# FEAT-048 / TASK-083 smoke: TLS + mTLS handshake/RPC (lab fixtures in-test).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
echo "==> cargo test -p server grpc::tls_tests"
cargo test -p server grpc::tls_tests -- --nocapture
echo "OK: tonic TLS/mTLS handshake + RPC smoke passed (TLS 1.3-capable rustls)"
