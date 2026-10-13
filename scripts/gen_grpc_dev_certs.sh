#!/usr/bin/env bash
# Generate self-signed gRPC TLS certs for local/compose smoke (FEAT-048).
# Not for production. Never commit real private keys.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/server/certs"
mkdir -p "$OUT"
if ! command -v openssl >/dev/null 2>&1; then
  echo "error: openssl required to generate dev certs" >&2
  exit 1
fi
openssl req -x509 -newkey rsa:2048 -nodes \
  -keyout "$OUT/server.key" \
  -out "$OUT/server.crt" \
  -days 30 \
  -subj "/CN=localhost" \
  -addext "subjectAltName=DNS:localhost,IP:127.0.0.1"
chmod 600 "$OUT/server.key"
echo "Wrote $OUT/server.crt and $OUT/server.key"
echo "Smoke: cargo test -p server grpc::tls_tests -- --nocapture"
echo "Or: openssl s_client -connect 127.0.0.1:8444 -tls1_3 </dev/null"
