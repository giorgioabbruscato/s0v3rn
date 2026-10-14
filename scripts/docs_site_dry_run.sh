#!/usr/bin/env bash
# FEAT-065: docs site dry-run — local static files only. NEVER deploys to cloud.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
need=(
  docs/index.html
  docs/architecture.html
  docs/threat-model.html
  docs/self-host.html
  docs/self-host-quickstart.md
  docs/styles.css
  docker-compose.grpc-tls.yml
  server/Dockerfile
  _config/deployment.md
  _config/m6-launch-readiness-pack.md
  .env.example
)
for f in "${need[@]}"; do
  [[ -f "$f" ]] || { echo "MISSING: $f"; exit 1; }
done
grep -q 'docs/index.html' _config/m6-launch-readiness-pack.md || {
  echo "MISSING docs link from M6 pack"; exit 1;
}
grep -q 'self-host-quickstart' _config/store/listing-assets-checklist.md || {
  echo "MISSING docs link from store listing checklist"; exit 1;
}
# TASK-110: deployment docs match SOVEREIGN_* + existing .env.example
grep -q 'SOVEREIGN_DB_KEY_HEX' .env.example || { echo "MISSING SOVEREIGN_DB_KEY_HEX in .env.example"; exit 1; }
grep -q 'cp \.env\.example' _config/deployment.md || { echo "MISSING cp .env.example in deployment.md"; exit 1; }
# Stale instruction patterns only (mentions in "removed/no longer" prose are OK).
if grep -nE 'NODE_PRIVATE_KEY|Default credentials: admin' _config/deployment.md \
  | grep -vE 'no legacy|removed|not ship|do not assume'; then
  echo "STALE: NODE_PRIVATE_KEY or Grafana default credentials still instructed in deployment.md"; exit 1
fi
if grep -qE '0123456789abcdef0123456789abcdef' .env.example; then
  echo "LAB KEY must not appear in .env.example"; exit 1
fi
python3 scripts/check_openapi_routes.py
echo "OK: FEAT-065 docs site dry-run (local/static; no cloud publish)"
echo "OK: TASK-110 env/deployment docs alignment"
echo "OK: TASK-086 OpenAPI route inventory"
echo "Human public hosting → #9"
