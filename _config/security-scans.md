# Security scan gates (TASK-108 / SC-MED-008)

PR/push CI and local verify for dependency advisories and secret scanning.

## Entrypoints

| Path | Role |
|------|------|
| `scripts/security_scans.sh` | **Required** local / verify-stage run (private repo may have Actions disabled) |
| `.github/workflows/security-scans.yml` | GitHub Actions: `cargo audit`, `npm audit`, gitleaks, OpenAPI route drift (TASK-086); Actions pinned to full SHAs |
| `scripts/check_openapi_routes.py` | Axum `.route` set must equal `server/openapi.yaml` |
| `.gitleaks.toml` | Allowlist for Accepted-Risk lab fixtures only |
| `.pre-commit-config.yaml` | Optional local gitleaks hook |

```bash
./scripts/security_scans.sh
```

## Fail policy

| Gate | Fail when |
|------|-----------|
| `cargo audit` | Any unsuppressed **vulnerability** (RustSec). Unmaintained/unsound **warnings** do not fail (triage separately). |
| `npm audit --omit=dev --audit-level=high` in `web/` and `desktop/` | High or critical production dependency advisories |
| `gitleaks detect` | Finding not covered by `.gitleaks.toml` allowlist |

## Refresh allowlists / baselines

1. **Do not** blanket-ignore new secrets. Only Accepted-Risk **lab fixtures** or proven false positives.
2. Documented lab SQLCipher samples (`01234567…abcdef`, `fedcba98…3210`) are already allowlisted — they remain refuse-on-start outside `SOVEREIGN_LAB` (TASK-104).
3. To add an allowlist entry: edit `.gitleaks.toml`, cite the TASK/FEAT or Accepted Risk note in the commit message, and re-run `./scripts/security_scans.sh`.
4. To suppress a RustSec ID: add an `[advisories]` ignore in workspace `audit.toml` **only** with a dated rationale; prefer upgrading the crate (coordinate with TASK-107 advisory policy).
5. Optional JSON baseline: `gitleaks detect --report-path stages/03_verify/output/gitleaks-baseline.json --exit-code 0` then use `--baseline-path` only for historical noise already triaged — prefer regex allowlist for fixtures.

## Action SHA pins

Third-party Actions in `.github/workflows/*` must use `uses: org/action@<40-char-sha> # vX.Y.Z` (tag comment for humans). When bumping, resolve the tag’s commit SHA and update every workflow file.

## Operator follow-up (out of agent scope)

- Enable GitHub Secret Scanning + push protection when the repository is public.
- Re-enable automatic push/PR triggers if Actions were disabled for private-repo billing.
