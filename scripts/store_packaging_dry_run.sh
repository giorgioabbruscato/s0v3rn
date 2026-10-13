#!/usr/bin/env bash
# FEAT-061: store packaging dry-run — docs/checklists only. NEVER uploads.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

need=(
  _config/store/packaging-runbook.md
  _config/store/privacy-nutrition-labels.md
  _config/store/listing-assets-checklist.md
  _config/store/rollback-hotfix.md
  _config/features/FEAT-061-store-packaging.md
  _config/tasks/TASK-061-store-packaging.md
)

for f in "${need[@]}"; do
  [[ -f "$f" ]] || { echo "MISSING: $f"; exit 1; }
done

# Scan store docs only (not this script) for accidental upload automation.
if command -v rg >/dev/null 2>&1; then
  hits="$(rg -n 'fastlane deliver|upload_to_play_store|androidpublisher/v3' _config/store || true)"
  if [[ -n "$hits" ]]; then
    echo "REFUSE: upload automation detected in _config/store"
    echo "$hits"
    exit 1
  fi
fi

if command -v flutter >/dev/null 2>&1; then
  (cd mobile && flutter pub get >/dev/null)
fi

echo "OK: FEAT-061 packaging dry-run (no store upload)"
echo "Human upload remains [#9] — do not automate."
