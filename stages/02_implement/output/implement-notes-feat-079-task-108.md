# Implement notes — TASK-108 (CI secret/dependency scans)

## Changes

- `scripts/security_scans.sh` — `cargo audit` + `npm audit --omit=dev --audit-level=high` (web/desktop) + `gitleaks detect`
- `.github/workflows/security-scans.yml` — PR/push/`workflow_dispatch`; Actions pinned to full SHAs
- `.github/workflows/mobile-device-builds.yml` — Action SHA pins
- `.gitleaks.toml` — `useDefault = true` + lab-fixture allowlists
- `.pre-commit-config.yaml` — optional gitleaks hook
- `_config/security-scans.md` — fail policy + allowlist refresh

## Verify

```bash
./scripts/security_scans.sh
# intentional throwaway PEM must fail gitleaks (see TASK-108 test plan)
```

## Notes

Private-repo Actions may stay disabled; local script is the required verify path until public/Actions re-enable.
