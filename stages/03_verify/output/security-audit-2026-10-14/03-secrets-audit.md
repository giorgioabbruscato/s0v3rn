# Secrets Audit Report

## Scope: SovereignChat repo `/Users/giorgio/Documents/GitHub/s0v3rn` (tracked source, full git history ~80 commits, Docker/Compose, GitHub Actions, configs under `server/`, `crates/`, `_config/deployment.md`, `.gitignore`)

## Date: 2026-10-14

**Method:** Secrets-audit skill Part 1 + Part 2. Provider key-prefix greps scoped via `git ls-files`; full-history `git grep` / `git log -S` for Stripe/AWS/GitHub/GCP/Slack/OpenAI/Anthropic patterns; assignment/PEM/JWT/env entropy triage; posture review of gitignore, env docs, CI, Docker build-args, rotation, workload identity. `gitleaks` / `trufflehog` / `detect-secrets` were **not installed** in this environment — findings are static. No history rewrite. No found credentials were used against providers.

**Layer 3 refs loaded:** `_config/security.md`, `_config/deployment.md`, `_config/security-audit-cadence.md` (plus stage contract `stages/03_verify/CONTEXT.md`).

---

### Live leaked secrets found

| Provider | Location | First seen (commit / date) | Verified live? | Rotation status |
|---|---|---|---|---|
| — | *None found* | — | — | — |

**High-confidence provider prefixes checked (current tree + all commits):**

| Pattern family | Result |
|---|---|
| Stripe `sk_live_` / `sk_test_` / `rk_live_` / `whsec_` | No matches |
| AWS `AKIA` / `ASIA` access key IDs | No matches |
| GitHub `gh[pousr]_` | No matches |
| Google `AIza…` API keys; `service_account` JSON | No matches |
| Slack `xox[baprs]-` | No matches |
| OpenAI `sk-…` / Anthropic `sk-ant-…` | No matches |
| Tracked `.env*` / committed PEM private keys / JWT-looking blobs | No matches |
| `google-services.json` / Android keystores in git | No matches |

**False positives / non-secrets triaged (not live leaks):**

| Item | Location | Disposition |
|---|---|---|
| Opaque push token fixtures (`opaque-fixture-token`, `fcm-opaque-token`, `fcm-opaque-token-xyz`) | `mobile/lib/push/…`, `mobile/test/…`, `server/src/push.rs` | **Accepted Risk** — test/fixture strings, not provider credentials |
| BIP-39 / mnemonic mentions | docs + crypto APIs | Documentation / API surface only; no real seed phrases in repo |
| Lab SQLCipher hex `01234567…abcdef` / `fedcba98…3210` | `server/config/default.toml`, compose overlays, smoke scripts, tests | **Not a cloud provider leak**; documented lab defaults — see posture (naive-deploy risk) |

**Live / high-confidence leaked secrets count: 0**

---

### Secrets-management posture

| Category | Status | Notes |
|---|---|---|
| Secrets in Git history (provider keys) | Pass | Full-history prefix scan clean across ~80 commits (repo since 2026-09-21) |
| `.env` committed | Pass (today) | No `.env` / credentials files ever added in history |
| `.gitignore` covers `.env*` | **Fail** | Root `.gitignore` ignores `server/certs/`, `*.pem` (with testdata exception) but **does not** list `.env`, `.env.*`, or `!.env.example`. `git check-ignore .env` → not ignored |
| `.env.example` pattern | **Gap** | `_config/deployment.md` instructs `cp .env.example .env` but **`.env.example` does not exist**; current runtime uses TOML + `SOVEREIGN_*` env |
| Hardcoded secrets in source | **Warn** | Demo `db_key_hex` in `server/config/default.toml` and `SOVEREIGN_DB_KEY_HEX` in `docker-compose.grpc-tls.yml` / `docker-compose.federation.yml` / smoke scripts. README warns lab-only; naive prod deploy would reuse a public key |
| Secrets in Docker image / build-args | Pass | `server/Dockerfile` only sets `SOVEREIGN_DATA_DIR`; no `ARG` secrets, no `--build-arg` secret pattern. Compose mounts certs as volumes (good) |
| Secrets via env at runtime | Partial | Documented path: `SOVEREIGN_DB_KEY_HEX`, `SOVEREIGN_GRPC_TLS_*` (`_config/deployment.md`, `docs/self-host-quickstart.md`). Acceptable for self-host/lab; no secrets manager yet |
| Secrets manager (Vault / AWS SM / GCP / Doppler) | **Missing** | No integration; self-host model expects operator-supplied env/mount |
| Workload identity federation | N/A / Missing | No cloud workload identity (IRSA / WIF / managed identity). Appropriate for pure self-host today; revisit before any managed cloud offering |
| CI secrets handling | Pass (current) | Single workflow `.github/workflows/mobile-device-builds.yml`: `workflow_dispatch` only; explicitly **no store signing secrets**; no `secrets.*` references; no `pull_request_target` |
| Secret scanning in CI / pre-commit | **Missing** | No `.pre-commit-config.yaml`; no gitleaks/trufflehog/detect-secrets job; GitHub Secret Scanning / push protection not verified from repo config (private-repo Actions disabled by design) |
| TLS / key material ignore rules | Pass | `server/certs/` + `*.pem` ignored; compose comments forbid committing prod keys; `scripts/gen_grpc_dev_certs.sh` path is lab self-signed |
| Rotation policy | Partial | Docs: node key rotate ~90d; DB key rotate via new DB + offline migrate (`deployment.md`). No automated rotation or break-glass secrets-manager procedure |
| Access logging for secret reads | Missing | N/A without a secrets manager; env vars not auditable at Get/Decrypt granularity |
| Cross-environment isolation | N/A | No staging/prod cloud split in-repo; lab compose keys shared by design |
| Frontend bundle env exposure | Low risk today | `VITE_SOVEREIGN_NODE_URL` is a URL, not a secret; no `NEXT_PUBLIC_*` secret patterns found |
| Logging / crash dump scrubbing | Policy OK | `_config/security.md`: never log keys/seeds/tokens; FEAT-006 non-leakage tests. No Sentry/Datadog env-dump config present |
| Policy / cadence | Pass | Quarterly security cadence (FEAT-055); “no secrets in artifacts”; TASK notes forbid secrets in git |

---

### Recommendations

| Priority | Item | Owner | Deadline |
|---|---|---|---|
| P0 | Add to root `.gitignore`: `.env`, `.env.*`, `!.env.example` (and optionally `!.env*.example`) so local operator secrets cannot be accidentally committed | Maintainers | Immediate |
| P0 | Before any public/internet-facing node: generate a unique `SOVEREIGN_DB_KEY_HEX` (and TLS keys); never ship with `0123456789abcdef…` / compose lab values. If those lab keys were ever used on a reachable host, **rotate** (new encrypted DB + migrate offline) and treat old key as public | Operators / Maintainers | Before first non-lab deploy |
| P1 | Add secret scanning: `gitleaks` (or equivalent) as pre-commit + CI on push/PR; enable GitHub Secret Scanning + push protection when the repo is public | Maintainers | Next hardening sprint |
| P1 | Align docs with reality: either add a real `.env.example` listing `SOVEREIGN_*` only (placeholders), or remove the stale `cp .env.example` / `NODE_PRIVATE_KEY` / Grafana-default-credentials path from `_config/deployment.md` | Maintainers | Next docs pass |
| P1 | Keep lab DB keys out of “copy-paste prod” paths: prefer Compose `env_file: .env` (gitignored) over inlined hex in committed YAML for any overlay that might be reused beyond lab | Maintainers | Before compose-as-prod guidance |
| P2 | Document operator secrets SOP: generation, storage (password manager / OS keychain / future secrets manager), 90d cert + DB-key rotation drill, break-glass if env mount missing | Maintainers | With self-host GA |
| P2 | When/if cloud-hosted control plane appears: introduce secrets manager + workload identity; ban long-lived cloud keys in CI | Platform | Before managed cloud |
| P3 | Install and baseline `gitleaks detect --source .` / optional `trufflehog git file://.` in verify scripts; archive baseline under `stages/03_verify/output/` | Maintainers | Next verify tooling pass |
| P3 | Mobile store signing (when enabled): use GitHub Environments + OIDC or encrypted secrets; never commit keystores; keep workflow comment discipline from FEAT-044 | Mobile owners | Store packaging (FEAT-061) |

**Disposition summary**

| Finding | Disposition |
|---|---|
| No provider API keys / tokens in source or history | **Fixed** (clean — no action) |
| Missing `.env*` gitignore | **Deferred** → P0 recommendation |
| Lab hardcoded `db_key_hex` | **Accepted Risk** for local/lab with README warning; becomes Critical if used in production without rotation |
| No automated secret scanning | **Deferred** → P1 |
| Stale `.env.example` docs | **Deferred** → P1 |
| No secrets manager / workload identity | **Accepted Risk** for current self-host architecture |

---

### Evidence appendix (commands / coverage)

```text
# Tracked + history provider prefixes
git ls-files | xargs grep -E 'sk_live_|ghp_|AKIA[A-Z0-9]{16}|…'
git grep -E '<provider patterns>' $(git rev-list --all)

# History presence
git log -p -S "sk_live_" --all   # empty
git log --all --full-history -- '*.env' '*credentials*'  # empty

# Ignore posture
git check-ignore -v .env          # not ignored
git check-ignore -v server/certs/server.key  # ignored via server/certs/

# Tools unavailable here
gitleaks / trufflehog / detect-secrets  # not on PATH
```

**Boundaries honored:** authorized repo only; no history rewrite; no provider access with found material; static confirmation preferred.
