#!/usr/bin/env bash
# FEAT-062: cohort ops dry-run — docs only. NEVER recruits users.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
need=(
  _config/beta/cohort-acquisition-runbook.md
  _config/beta/support-incident-triage.md
  _config/beta/capacity-watch.md
  _config/beta/cohort-health-report-template.md
  stages/03_verify/output/network-load-baseline.md
  _config/capacity-instrumentation-plan.md
)
for f in "${need[@]}"; do
  [[ -f "$f" ]] || { echo "MISSING: $f"; exit 1; }
done
echo "OK: FEAT-062 cohort ops dry-run (no live acquisition)"
echo "Human recruit waived → #9"
