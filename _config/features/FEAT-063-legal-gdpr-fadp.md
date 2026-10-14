# FEAT-063: Legal / GDPR–FADP review pack

**ID:** FEAT-063  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.3: DPIA/processing records, retention/deletion/export claims vs product; counsel sign-off remains human.

## Behavior

Engineering legal pack is complete and reviewable; counsel sign-off waived via [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8).

## Architecture

- `_config/legal/gdpr-fadp-review-pack.md` (index)
- `_config/legal/dpia-processing-records.md`
- `_config/legal/retention-deletion-export-claims.md`
- Existing `_config/gdpr-fadp-ops.md`
- Privacy ops (TASK-109): `_config/privacy/breach-notification-appendix.md`, `sub-processor-dpa-checklist.md`
- REST DSAR inventory (TASK-086 / TASK-105): `_config/api-inventory.md` — `GET /user/data` not shipped
- `scripts/legal_pack_dry_run.sh`

## Public APIs / UI Surfaces

Operator/counsel documents only.

## Security and Privacy

No secrets or PII in pack; reinforces E2EE and log redaction.

## Configuration, Limits, and TTLs

See retention matrix and product TTLs (vault 24h, message TTL, IPFS unpin).

## Testing

- `./scripts/legal_pack_dry_run.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-063
- Counsel: [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)
- Roadmap Task 10.3

## How to Operate / Debug

1. `./scripts/legal_pack_dry_run.sh`
2. Humans complete counsel review and close #8.
