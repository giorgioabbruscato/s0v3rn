# Cohort health report template (no PII)

**Period:** YYYY-MM-DD → YYYY-MM-DD  
**Author:** (ops handle only — no email in git)

## Aggregates only

| Metric | Value |
|--------|-------|
| Invites issued (count) | |
| Active opaque identities (estimate) | |
| Median messages/day (ciphertext count) | |
| Nodes in cohort (count) | |
| S1 incidents | |
| S2 incidents | |
| Store track build version | |
| Unlock fail rate (aggregate %) | |
| Sync p95 (if measured) | |

## Capacity watch

| Check | OK? | Notes (no PII) |
|-------|-----|----------------|
| p95 vs Sprint 8 baseline | | |
| Disk / TTL | | |
| Federation error rate | | |
| IPFS error rate | | |

## Waivers / human blockers

| Item | Issue |
|------|-------|
| Live acquisition | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) |
| Legal counsel | [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) |
| Store upload | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) |

## Forbidden

Usernames, emails, phone numbers, recovery phrases, sealed blob hex, message plaintext, precise geolocation.
