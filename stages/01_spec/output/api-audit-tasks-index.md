# API audit → TASK drafts index

**Source:** `stages/03_verify/output/api-audit-report.md` (2026-10-14)  
**Umbrella feature draft:** `FEAT-078-api-security-hardening.md`  
**Location:** `stages/01_spec/output/` (drafts — promote to `_config/` after human review)  
**Disposition:** all new TASKs **Proposed** (open / todo)

## New TASK drafts

| ID | File | Title | Priority |
|----|------|-------|----------|
| TASK-078 | `TASK-078-capability-auth-middleware.md` | Capability-based auth middleware for REST | Critical |
| TASK-079 | `TASK-079-recovery-vault-guardian-auth.md` | Recovery vault guardian verification | Critical |
| TASK-080 | `TASK-080-message-bola-authorization.md` | Message retrieve/delete object authorization | Critical |
| TASK-081 | `TASK-081-prekey-upload-signature.md` | Prekey upload identity signature and OPK consume auth | Critical |
| TASK-082 | `TASK-082-api-rate-limits-resource-caps.md` | Global API rate limits and message resource caps | High |
| TASK-083 | `TASK-083-grpc-mtls-peer-auth.md` | gRPC mTLS and authenticated node status | High |
| TASK-084 | `TASK-084-secure-node-defaults.md` | Secure-by-default node networking and REST hardening | High |
| TASK-085 | `TASK-085-federation-peer-auth.md` | Federation peer authentication and trust | Medium |
| TASK-086 | `TASK-086-api-inventory-openapi.md` | API inventory reconciliation and OpenAPI | Medium |

**Counts:** 9 TASK drafts created (+ 1 FEAT-078 umbrella).  
**Findings covered:** 25 of 26 audit findings mapped into tasks/checklists.  
**Not tasked (Accepted Risk):** `[Info] API8: /health unauthenticated (expected)` — noted under TASK-084 (keep minimal).

## Finding → TASK map

| Severity | Finding (short) | TASK |
|----------|-----------------|------|
| Critical | API2 capability auth missing on REST | 078 |
| Critical | API1 message retrieve by swarm_id | 080 |
| Critical | API1 message delete without capability | 080 |
| Critical | API1 recovery vault by vault_id | 079 |
| Critical | API1 prekey upload overwrite | 081 |
| High | API2 guardian_token presence-only | 079 |
| High | API2 gRPC no mTLS | 083 |
| High | API5 reputation writes | 083 |
| High | API1/API5 swarm rotate | 078 |
| High | API4 missing rate limits | 082 |
| High | API4 unbounded TTL/size | 082 |
| High | API8 insecure defaults | 084 |
| Medium | API1 OPK consume | 081 |
| Medium | API6 federation claim-home | 085 |
| Medium | API5/API2 federation handshake | 085 |
| Medium | API6 vault OR REPLACE | 079 |
| Medium | API4 prekey rate key design | 082 |
| Medium | API8 body/CORS/headers | 084 |
| Medium | API9 inventory/GDPR/signatures drift | 086 |
| Medium | API10 federation client trust | 085 |
| Low | API3 swarm read exposure | 082 (rate-limit checklist) |
| Low | API4 push unbounded memory | 082 |
| Low | API8 gRPC error strings | 083 |
| Potential Low | API7 federation redirects | 085 |
| Info | API9 path drift / no OpenAPI | 086 |
| Info | API8 `/health` | Accepted — TASK-084 note only |

## Existing related TASKs (Done — do not duplicate; extend via new drafts)

| Existing | Relation |
|----------|----------|
| TASK-036 / FEAT-036 | Server config/defaults — extended by TASK-084 |
| TASK-038 / FEAT-038 | Messages API — extended by TASK-080 (+ size/TTL in 082) |
| TASK-039 / FEAT-039 | Prekeys + 100/min rate — extended by TASK-081 / 082 |
| TASK-040 / FEAT-040 | Swarm API — rotate auth in TASK-078 |
| TASK-041 / FEAT-041 | Recovery vault API — extended by TASK-079 |
| TASK-042 / FEAT-042 | gRPC NodeService — extended by TASK-083 |
| TASK-043 / FEAT-043 | Federation REST — extended by TASK-085 |
| TASK-048 / FEAT-048 | gRPC TLS 1.3 (mTLS phased) — TASK-083 is the mTLS follow-up |
| TASK-050 / FEAT-050 | Live federation — peer trust overlaps TASK-085 |
| TASK-010 / FEAT-010 | Client stranger rate limit — related, not a substitute for server API4 |
| TASK-063 / FEAT-063 | Legal GDPR/FADP — coordinate GDPR routes in TASK-086 |
| TASK-055 / TASK-056 | Audit cadence / finding burn-down — process only; not API remediations |

## Suggested implementation order

1. TASK-078 (capability middleware) → 079 / 080 / 081  
2. TASK-083 (gRPC mTLS) + TASK-085 (federation)  
3. TASK-082 (limits) + TASK-084 (defaults)  
4. TASK-086 (inventory) once routes stabilize  

## Next step (human)

Review drafts under `stages/01_spec/output/`, then promote FEAT-078 + TASK-078…086 into `_config/features/` and `_config/tasks/`.
