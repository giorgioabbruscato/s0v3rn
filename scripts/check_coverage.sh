#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

skipped=0
failed=0

have_workspace=0
if [[ -f Cargo.toml ]]; then
  have_workspace=1
fi

if [[ "$have_workspace" -eq 1 ]]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "check_coverage: cargo not found" >&2
    exit 1
  fi
  if cargo tarpaulin --version >/dev/null 2>&1; then
    echo "check_coverage: workspace unit coverage (fail under 80%)"
    cargo tarpaulin --out Xml --fail-under 80
    if [[ -f crates/sovereign-crypto/Cargo.toml ]]; then
      echo "check_coverage: sovereign-crypto coverage (fail under 100%)"
      # Exclude sibling crates so leftover workspace profraws cannot dilute the 100% gate.
      cargo tarpaulin --packages sovereign-crypto \
        --exclude-files '**/sovereign-storage/**' \
        --out Xml --fail-under 100
    fi
  else
    echo "check_coverage: cargo-tarpaulin not installed; run: cargo install cargo-tarpaulin" >&2
    failed=1
  fi
else
  echo "check_coverage: no Cargo.toml; skipping Rust coverage."
  skipped=1
fi

if [[ -f mobile/pubspec.yaml ]]; then
  if ! command -v flutter >/dev/null 2>&1; then
    echo "check_coverage: flutter not found" >&2
    exit 1
  fi
  echo "check_coverage: Flutter tests with coverage (fail under 80%)"
  (
    cd mobile
    flutter test --coverage
  )
  lcov_file="mobile/coverage/lcov.info"
  if [[ ! -f "$lcov_file" ]]; then
    echo "check_coverage: missing $lcov_file" >&2
    exit 1
  fi
  if command -v lcov >/dev/null 2>&1; then
    summary="$(lcov --summary "$lcov_file" 2>/dev/null || true)"
    pct="$(printf '%s\n' "$summary" | awk '/lines/ { gsub(/%/, "", $2); print $2; exit }')"
    if [[ -z "${pct:-}" ]]; then
      echo "check_coverage: could not parse lcov line coverage" >&2
      exit 1
    fi
    awk -v p="$pct" 'BEGIN { if (p + 0 < 80) { exit 1 } }' || {
      echo "check_coverage: Flutter line coverage ${pct}% is below 80%" >&2
      exit 1
    }
    echo "check_coverage: Flutter line coverage ${pct}%"
  else
    echo "check_coverage: lcov not installed; cannot enforce Flutter 80% threshold" >&2
    failed=1
  fi
else
  echo "check_coverage: no mobile/pubspec.yaml; skipping Flutter coverage."
  skipped=1
fi

if [[ "$failed" -ne 0 ]]; then
  exit 1
fi

if [[ "$have_workspace" -eq 0 && ! -f mobile/pubspec.yaml ]]; then
  echo "check_coverage: no source tree yet; nothing to measure."
fi

exit 0
