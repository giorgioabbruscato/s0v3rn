#!/usr/bin/env bash
# FEAT-064: sponsorship pack dry-run — docs only. NEVER recruits operators/sponsors.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
need=(
  _config/sponsorship/program-overview.md
  _config/sponsorship/operator-onboarding-checklist.md
  _config/sponsorship/success-metrics.md
)
for f in "${need[@]}"; do
  [[ -f "$f" ]] || { echo "MISSING: $f"; exit 1; }
done
echo "OK: FEAT-064 sponsorship pack dry-run"
echo "Human outreach tracked with beta ops → #9"
