#!/usr/bin/env bash
# FEAT-048 smoke: automated TLS handshake + RPC (preferred) or openssl TLS1.3 probe.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
echo "==> cargo test -p server grpc::tls_tests"
cargo test -p server grpc::tls_tests -- --nocapture
echo "OK: tonic TLS handshake + RPC smoke passed (TLS 1.3-capable rustls)"
