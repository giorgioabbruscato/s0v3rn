# Security audit remediation — TASK index (promoted)

**Source:** `stages/03_verify/output/security-audit-2026-10-14/00-executive-summary.md`  
**Status:** Promoted to `_config/features/` + `_config/tasks/` (autonomous completion loop).  
**Authoritative specs:** links below point at `_config/`.

Related features:

| FEAT | Scope | Status |
|------|--------|--------|
| [FEAT-078](../features/FEAT-078-api-security-hardening.md) | Capability auth, recovery, prekeys, rate/PoW/logs, gRPC mTLS, secure defaults, federation | P0 Done (TASK-086 OpenAPI remains) |
| [FEAT-079](../features/FEAT-079-security-audit-remediation.md) | DB-key/gitignore, DSAR/GDPR claims, signed push, `sharks`/`rustls`, CI scans, privacy ops, env docs | **Done** |

---

## P0 — This week (block public / internet-facing claims)

| # | Remediation (exec summary) | Unified IDs | TASK(s) | Priority | Status |
|---|----------------------------|-------------|---------|----------|--------|
| 1 | Authz message / prekey / recovery (+ guardian verify) | SC-CRIT-001–003; PRIV-009 | [078](../tasks/TASK-078-capability-auth-middleware.md) **Done**, [079](../tasks/TASK-079-recovery-vault-guardian-auth.md) **Done**, [080](../tasks/TASK-080-message-bola-authorization.md) **Done**, [081](../tasks/TASK-081-prekey-upload-signature.md) **Done** | Critical | **Done** |
| 2 | Refuse sample `db_key_hex`; `.env` gitignore | SC-HIGH-003; Secrets P0 | [104](../tasks/TASK-104-refuse-lab-db-key-env-gitignore.md) (+ [084](../tasks/TASK-084-secure-node-defaults.md) prod profile) | High | **Done** |
| 3 | DSAR erase/export + stop premature GDPR ✅ | SC-HIGH-007–009 | [105](../tasks/TASK-105-dsar-erase-export-gdpr-claims.md) | High | **Done** |
| 4 | Server PoW + rate/TTL/size + access audit logs | SC-HIGH-005, SC-MED-009; Hunt G-01/G-02 | [082](../tasks/TASK-082-api-rate-limits-resource-caps.md) | High | **Done** |
| 5 | TLS defaults; federation/gRPC peer auth; federation off by default | SC-HIGH-001, SC-HIGH-004; Hunt H3/H6 | [083](../tasks/TASK-083-grpc-mtls-peer-auth.md) **Done**, [084](../tasks/TASK-084-secure-node-defaults.md) **Done**, [085](../tasks/TASK-085-federation-peer-auth.md) **Done** | High | **Done** |

## P1 — Next hardening sprint

| # | Remediation (exec summary) | Related IDs | TASK(s) | Priority | Status |
|---|----------------------------|-------------|---------|----------|--------|
| 6 | Device-signed push + rate buckets; prekey PoP rates | SC-HIGH-002; Hunt H4/H8 | [106](../tasks/TASK-106-device-signed-push-registration.md) **Done**; PoP=[081](../tasks/TASK-081-prekey-upload-signature.md) **Done**; rates=[082](../tasks/TASK-082-api-rate-limits-resource-caps.md) **Done** | High | **Done** |
| 7 | Replace/mitigate `sharks`; bump `rustls` ≥ 0.23.46 | SC-HIGH-006 | [107](../tasks/TASK-107-sharks-rustls-advisory-mitigation.md) **Done** | High | **Done** |
| 8 | CI: `cargo audit` + `npm audit` + gitleaks; pin Action SHAs | SC-MED-008; Secrets P1 | [108](../tasks/TASK-108-ci-secret-dependency-scan-gates.md) **Done** | Medium | **Done** |
| 9 | Breach appendix 72h; retention jobs; DPA checklist | PRIV-006–008 | [109](../tasks/TASK-109-privacy-breach-retention-dpa.md) **Done** | Medium | **Done** |
| 10 | Align `.env.example` / deployment docs | Secrets P1 docs | [110](../tasks/TASK-110-env-example-deployment-docs.md) **Done** | Medium | **Done** |

Also promoted (inventory): [TASK-086](../tasks/TASK-086-api-inventory-openapi.md) (OpenAPI).

P2 items from the executive summary are **not** drafted here.

## Mobile MASVS drafts (not yet promoted)

FEAT-087 + TASK-087…103 remain under `stages/01_spec/output/` until a dedicated promote tick.

## Next implement

1. FEAT-079 P1 closed. Next agent work: [TASK-086](../tasks/TASK-086-api-inventory-openapi.md) (OpenAPI) or promote FEAT-087 mobile MASVS drafts from `stages/01_spec/output/`.
2. Keep human waivers [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) out of agent scope.
