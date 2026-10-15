# CI / GitHub Actions — intentionally paused

All automatic pipeline triggers are disabled until a human explicitly asks to re-enable them.

## Current workflows (`.github/workflows/`)

| Workflow | Auto triggers | Manual |
|----------|---------------|--------|
| `security-scans` | **off** (was push + pull_request) | `workflow_dispatch` |
| `mobile-device-builds` | off | `workflow_dispatch` |
| `mobile-ffi` | off | `workflow_dispatch` |
| `android-release-signing` | off | `workflow_dispatch` |

Workflow YAML files were **not** deleted. Manual runs via Actions UI / `workflow_dispatch` still work if Actions are enabled for the repo.

## Re-enable later

1. **Preferred (API):** after `gh auth login`,  
   `gh workflow enable <name>` for each workflow (if they were disabled via `gh workflow disable`).
2. **YAML:** restore `push` / `pull_request` under `on:` in `security-scans.yml` (see comments in that file). The other three were already dispatch-only.
3. Do **not** re-enable until the user says so.
