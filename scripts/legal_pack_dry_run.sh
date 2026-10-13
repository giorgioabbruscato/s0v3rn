#!/usr/bin/env bash
# FEAT-063: legal pack dry-run — docs only. NEVER claims counsel sign-off.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
need=(
  _config/gdpr-fadp-ops.md
  _config/legal/dpia-processing-records.md
  _config/legal/retention-deletion-export-claims.md
  _config/legal/gdpr-fadp-review-pack.md
)
for f in "${need[@]}"; do
  [[ -f "$f" ]] || { echo "MISSING: $f"; exit 1; }
done
grep -q '#8' _config/legal/gdpr-fadp-review-pack.md || { echo "MISSING waiver #8"; exit 1; }
echo "OK: FEAT-063 legal pack dry-run"
echo "Counsel sign-off waived for engineering → #8"
