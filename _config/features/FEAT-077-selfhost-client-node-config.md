# FEAT-077: Self-host client node configuration

**ID:** FEAT-077  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Company and individual operators can run Docker nodes, but clients still default to local/dev URLs with little in-app guidance. Wave A needs a clear “point this app at your node” path (in-app + docs) without an org admin console or message-access backdoor.

## Behavior

Happy path: operator deploys node per existing self-host quickstart; users open Settings → Network / Node; enter base URL (and TLS notes); app validates health endpoint; subsequent chat/push/prekey traffic uses that node; docs link from UI to `docs/self-host-quickstart.md` / FEAT-065 materials.

Edge cases:

- Invalid URL / health fail → refuse save or save with warning; do not send credentials to random hosts without confirm.
- Cleartext HTTP → **release rejects all `http://`** (TASK-093); debug allows
  localhost / `10.0.2.2` only (ack cannot enable remote cleartext). Android NSC
  denies cleartext by default; debug NSC allowlists loopback.
- Switching nodes mid-session → document session/prekey implications; require confirm.
- No enterprise SSO, user directory, or admin message viewer in this FEAT.

## Architecture

- Flutter + Tauri settings UI storing node base URL in sealed/local prefs
- Health: existing server health (FEAT-036)
- Docs: FEAT-065 public docs / self-host quickstart

Data flow: user enters URL → health check → persist → clients use for REST/gRPC endpoints.

Dependencies: FEAT-036, FEAT-052/065 packs, FEAT-070, FEAT-076.

## Public APIs / UI Surfaces

- Settings: Node URL, health status indicator, link to self-host docs
- Env override still works for power users/CI
- Errors: `HEALTH_FAILED`, `INVALID_URL`, `INSECURE_HTTP`

## Security and Privacy

- Operators process opaque ciphertext only — UI must not imply admin plaintext access
- No PII collected for “company account”
- Warn / refuse insecure transport (TASK-093 NSC + release HTTPS-only)

## Configuration, Limits, and TTLs

- Default URL for dev: `http://127.0.0.1:8443` (or current documented default)
- None otherwise

## Testing

- Unit: URL validation; health success/fail
- Manual: point mobile and desktop at compose stack; chat works
- Docs link resolves in-repo

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A; `_config/features/FEAT-065-public-docs-site.md`
- Tasks: TASK-077
- Changelog: Unreleased FEAT-077

## How to Operate / Debug

1. Run Docker node; open Settings → set URL → health green.
2. Send message; confirm traffic hits operator node.
3. Misconfigured TLS → health fail; fix certs per self-host docs — no support path that reads user messages.
