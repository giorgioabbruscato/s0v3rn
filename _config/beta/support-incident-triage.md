# Support / incident triage runbook (FEAT-062)

**No PII** in tickets filed from this template — use opaque device/public ids only when user-provided.

## Severity

| Sev | Meaning | Response target (ops) |
|-----|---------|------------------------|
| S1 | Widespread unlock/sync failure or key-loss class bug | Page on-call; freeze invites |
| S2 | Single-node outage / federation peer down | Restore node; quarantine peer |
| S3 | Client UX defect, non-blocking | Backlog issue |
| S4 | Docs / packaging question | Docs PR |

## Triage steps

1. **Classify** using severity table; never ask for PIN, mnemonic, or sealed blob hex.
2. **Reproduce** on local node / fixture gates (`./scripts/biometric_integrity_smoke.sh`, device sync, chat smokes).
3. **Contain** — revoke device (FEAT-059), rotate node TLS certs, lower TTLs if disk pressure.
4. **Communicate** — status blurb without user identifiers.
5. **Close** — link fix SHA; update cohort health report aggregates only.

## Common playbooks

| Symptom | First checks |
|---------|----------------|
| Unlock failed | Integrity fail screen? PIN length? Keystore `BACKEND` (FEAT-060/051) |
| Sync stuck | Pairing TTL; revoke/re-link; `<30s` smoke (FEAT-059) |
| Federation errors | TLS peer URL; FEAT-050 smoke; no cleartext fallback |
| IPFS Large-tier | Kubo up; `SOVEREIGN_IPFS_*`; FEAT-049 smoke |

## Privacy breach (GDPR Art. 33/34)

If personal data on a node may be involved, follow **[`../privacy/breach-notification-appendix.md`](../privacy/breach-notification-appendix.md)** (TASK-109 / PRIV-007): stamp `awareness_utc`, start the **72-hour** Art. 33 clock, scope tables/counts only, escalate counsel [#8]. Do not put secrets or ciphertext in tickets.

## Escalation

- Security findings → [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6)
- Legal / privacy copy → [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)
- Store / acquisition → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
