# Retention / deletion / export claims vs product (FEAT-063)

Maps public-facing claims to implemented behavior. Counsel finalization → [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8).

## Claims matrix

| Claim | Product behavior | Evidence |
|-------|------------------|----------|
| No phone/email accounts | Protocol has no PII directory | `project-overview.md`, identity FEATs |
| Messages are E2EE | Server stores sealed ciphertext | crypto crates, message APIs |
| Auto-deletion / TTL | Configurable message TTL + cleanup; prekey/OPK/swarm/rate_limit GC (7d/7d/7d/24h) | FEAT-038/041; TASK-109; `gdpr-fadp-ops.md` |
| Recovery vault expires | Hard 24h vault TTL | FEAT-041 |
| Right to erasure (operator) | Delete ciphertext rows when user supplies controlling ids; no central registry | `gdpr-fadp-ops.md` |
| Data portability | Client-side mnemonic / sealed identity export | ADR-001, identity screens |
| IPFS Large-tier removable | Unpin/delete path | FEAT-049 |
| Device unlink | Revoke linked device | FEAT-059 |
| Logging without PII | Redaction rules | `gdpr-fadp-ops.md`, security.md |

## Gaps / human review

| Gap | Owner |
|-----|-------|
| Published privacy policy URL copy | Counsel / ops [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) |
| Hosted-beta DPA between project and users | Counsel [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) |
| Store nutrition label final wording | Human upload path [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) + FEAT-061 pack |

## Verification commands (local)

```bash
./scripts/legal_pack_dry_run.sh
# Product smokes remain local-only — never prod cloud.
```
