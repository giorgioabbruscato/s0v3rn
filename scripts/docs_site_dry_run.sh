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
echo "OK: FEAT-065 docs site dry-run (local/static; no cloud publish)"
echo "Human public hosting → #9"
