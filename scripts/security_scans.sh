#!/usr/bin/env bash
# TASK-108 / SC-MED-008 — local/CI-equivalent secret + dependency scan gates.
# Required when GitHub Actions are disabled (private-repo default).
# Policy: `_config/security-scans.md`
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

failed=0

run_step() {
  local name="$1"
  shift
  echo "==> $name"
  if "$@"; then
    echo "OK: $name"
  else
    echo "FAIL: $name" >&2
    failed=1
  fi
}

if ! command -v cargo >/dev/null 2>&1; then
  echo "security_scans: cargo not found" >&2
  exit 1
fi

if ! command -v cargo-audit >/dev/null 2>&1; then
  echo "security_scans: cargo-audit missing; install: cargo install cargo-audit --locked" >&2
  exit 1
fi

# Fail on unsuppressed RustSec vulnerabilities (warnings alone do not fail).
run_step "cargo audit" cargo audit

if ! command -v npm >/dev/null 2>&1; then
  echo "security_scans: npm not found" >&2
  failed=1
else
  for dir in web desktop; do
    if [[ ! -f "$dir/package.json" ]]; then
      echo "security_scans: skip missing $dir/package.json"
      continue
    fi
    # Policy: fail on high/critical production deps (--omit=dev --audit-level=high).
    (
      cd "$dir"
      if [[ -f package-lock.json ]]; then
        npm ci --ignore-scripts >/dev/null
      else
        npm install --ignore-scripts >/dev/null
      fi
      npm audit --omit=dev --audit-level=high
    ) && echo "OK: npm audit ($dir)" || {
      echo "FAIL: npm audit ($dir)" >&2
      failed=1
    }
  done
fi

if ! command -v gitleaks >/dev/null 2>&1; then
  echo "security_scans: gitleaks missing; install: brew install gitleaks (or see _config/security-scans.md)" >&2
  failed=1
else
  # Full git history + working tree; allowlist in .gitleaks.toml.
  run_step "gitleaks detect" gitleaks detect --source "$ROOT" --config "$ROOT/.gitleaks.toml" --verbose
fi

if [[ "$failed" -ne 0 ]]; then
  echo "security_scans: one or more gates failed" >&2
  exit 1
fi

echo "security_scans: all gates passed"
exit 0
