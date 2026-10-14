# Security audit → TASK index (draft)

**Source:** `stages/03_verify/output/security-audit-2026-10-14/00-executive-summary.md`  
**Stage:** `01_spec` drafts — **promoted** to `_config/features/`, `_config/tasks/`, and `_config/sprints/15_SECURITY_AUDIT_TASKS.md`.  
**Authoritative copies live under `_config/`.** Implement from promoted paths only.

Related features:

| FEAT | Scope |
|------|--------|
| [FEAT-078](./FEAT-078-api-security-hardening.md) | Capability auth, recovery, prekeys, rate/PoW/logs, gRPC mTLS, secure defaults, federation |
| [FEAT-079](./FEAT-079-security-audit-remediation.md) | DB-key/gitignore, DSAR/GDPR claims, signed push, `sharks`/`rustls`, CI scans, privacy ops, env docs |

---

## P0 — This week (block public / internet-facing claims)

| # | Remediation (exec summary) | Unified IDs | TASK(s) | Priority |
|---|----------------------------|-------------|---------|----------|
| 1 | Authz message / prekey / recovery (+ guardian verify) | SC-CRIT-001–003; PRIV-009 | [078](./TASK-078-capability-auth-middleware.md), [079](./TASK-079-recovery-vault-guardian-auth.md), [080](./TASK-080-message-bola-authorization.md), [081](./TASK-081-prekey-upload-signature.md) | Critical |
| 2 | Refuse sample `db_key_hex`; `.env` gitignore | SC-HIGH-003; Secrets P0 | [104](./TASK-104-refuse-lab-db-key-env-gitignore.md) (+ [084](./TASK-084-secure-node-defaults.md) prod profile) | High |
| 3 | DSAR erase/export + stop premature GDPR ✅ | SC-HIGH-007–009 | [105](./TASK-105-dsar-erase-export-gdpr-claims.md) | High |
| 4 | Server PoW + rate/TTL/size + access audit logs | SC-HIGH-005, SC-MED-009; Hunt G-01/G-02 | [082](./TASK-082-api-rate-limits-resource-caps.md) | High |
| 5 | TLS defaults; federation/gRPC peer auth; federation off by default | SC-HIGH-001, SC-HIGH-004; Hunt H3/H6 | [083](./TASK-083-grpc-mtls-peer-auth.md), [084](./TASK-084-secure-node-defaults.md), [085](./TASK-085-federation-peer-auth.md) | High |

## P1 — Next hardening sprint

| # | Remediation (exec summary) | Related IDs | TASK(s) | Priority |
|---|----------------------------|-------------|---------|----------|
| 6 | Device-signed push + rate buckets; prekey PoP rates | SC-HIGH-002; Hunt H4/H8 | [106](./TASK-106-device-signed-push-registration.md); PoP=[081](./TASK-081-prekey-upload-signature.md); rates=[082](./TASK-082-api-rate-limits-resource-caps.md) | High |
| 7 | Replace/mitigate `sharks`; bump `rustls` ≥ 0.23.46 | SC-HIGH-006 | [107](./TASK-107-sharks-rustls-advisory-mitigation.md) | High |
| 8 | CI: `cargo audit` + `npm audit` + gitleaks; pin Action SHAs | SC-MED-008; Secrets P1 | [108](./TASK-108-ci-secret-dependency-scan-gates.md) | Medium |
| 9 | Breach appendix 72h; retention jobs; DPA checklist | PRIV-006–008 | [109](./TASK-109-privacy-breach-retention-dpa.md) | Medium |
| 10 | Align `.env.example` / deployment docs | Secrets P1 docs | [110](./TASK-110-env-example-deployment-docs.md) | Medium |

P2 items from the executive summary are **not** drafted here.

---

## New drafts this pass

| Path | ID | Title | Tier |
|------|-----|-------|------|
| `FEAT-079-security-audit-remediation.md` | FEAT-079 | Four-domain security audit remediation | — |
| `TASK-104-refuse-lab-db-key-env-gitignore.md` | TASK-104 | Refuse lab SQLCipher key and ignore `.env` | P0 |
| `TASK-105-dsar-erase-export-gdpr-claims.md` | TASK-105 | DSAR erase/export and GDPR claim alignment | P0 |
| `TASK-106-device-signed-push-registration.md` | TASK-106 | Device-signed push registration | P1 |
| `TASK-107-sharks-rustls-advisory-mitigation.md` | TASK-107 | Mitigate `sharks` and bump `rustls` | P1 |
| `TASK-108-ci-secret-dependency-scan-gates.md` | TASK-108 | CI secret and dependency scan gates | P1 |
| `TASK-109-privacy-breach-retention-dpa.md` | TASK-109 | Breach appendix, retention jobs, DPA checklist | P1 |
| `TASK-110-env-example-deployment-docs.md` | TASK-110 | Align `.env.example` and deployment docs | P1 |

## Amended (SC-* / P0 cross-refs)

TASK-078 … TASK-085, FEAT-078 — sprint set to `security-audit-2026-10-14 P0`; TASK-082 expanded for PoW + access logs; TASK-085 priority High for P0 #5.

## Human review before promote / implement

1. Confirm merge of P0 #1 across TASK-078–081 (not a single mega-task) is acceptable.
2. Confirm TASK-082 owns both rate caps and PoW/access logs (exec P0 #4).
3. Confirm FEAT-079 vs FEAT-078 split (API authz vs privacy/secrets/CI).
4. Counsel [#8] / FEAT-063 remains human-owned — TASK-105 only aligns engineering claims.
5. After approval: promote FEAT/TASK markdown into `_config/features/` and `_config/tasks/`, then run `02_implement`.

## Questionnaire note

`setup/questionnaire.md` is filled for ongoing security/docs queue; no blocker for drafting. Human waivers (#5/#7/#8/#9) still apply for hire/legal/store items.
