# Privacy breach notification appendix (TASK-109 / PRIV-007)

**Audience:** node operators / on-call  
**Legal status:** Engineering runbook only. Counsel review of notice copy → [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8).  
**Cross-link:** [`../beta/support-incident-triage.md`](../beta/support-incident-triage.md) (S1–S4 ops)

This appendix adds the GDPR **Art. 33** (supervisory authority, **72 hours**) and **Art. 34** (data subject) path when a personal-data breach may involve node-held data. Swiss FADP breach duties should be treated as parallel — counsel [#8] confirms jurisdiction-specific wording.

## Hard rules for tickets and status pages

- **Never** paste DB keys, guardian tokens, push tokens, ciphertext hex, PEMs, mnemonics, PINs, or full `Sov_…` lists into tickets.
- Prefer opaque hashes (`subject_hash` = SHA-256 of `sovereign_id`), row counts, time ranges, and node_id.
- Treat lab sample keys as compromised if they were ever used on a reachable host (TASK-104).

## When the Art. 33 clock starts (“awareness”)

Awareness starts when **ops or engineering** has a reasonable belief that a security incident **may** involve personal data (ciphertext + routing metadata, push directory, prekeys, recovery vaults, federation lookups), not when root cause is fully known.

Record immediately:

| Field | Example |
|-------|---------|
| `awareness_utc` | ISO-8601 UTC when the belief formed |
| `deadline_art33_utc` | `awareness_utc + 72h` |
| `sev` | Map to S1–S4; privacy breach often S1/S2 |
| `owners` | on-call ops + privacy/legal escalate ([#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)) |

## Detection → escalate → 72h → Art. 34

```text
1. Detect / report (monitor, user report, audit finding)
2. Stamp awareness_utc + Art.33 deadline
3. Contain (rotate keys/certs, revoke devices, disable push/federation, lower TTLs)
4. Scope personal-data impact (tables below; counts only)
5. Escalate counsel/ops (#8) — do not wait for perfect RCA before Art.33 if risk is high
6. Notify supervisory authority within 72h when required (counsel decides wording)
7. Art.34 user notice only when high risk to rights/freedoms (counsel criteria)
8. Close: fix SHA, retention of evidence without new PII registry
```

## Personal-data scoping checklist (node-held)

Query/export **counts and hashes only** — no ciphertext bodies in tickets.

| Store | What it may hold | Scope questions |
|-------|------------------|-----------------|
| `messages` | Sealed blobs + `owner_id` / swarm | Time window? owners affected (hashed)? |
| `prekeys` / `used_opks` | Sealed bundles / OPK ids | Which `sovereign_id` hashes? |
| `swarm_assign` | Routing metadata | Epoch / peer set size? |
| `recovery_vaults` | Sealed fragments (24h TTL) | Active vault count? |
| `rate_limits` | Bucket keys (may embed fingerprints) | Window range? |
| Push directory (memory) | Opaque device tokens | Token invalidate path? |
| IPFS / Kubo (optional) | Encrypted Large-tier CIDs | Pins to unpin? |
| Federated peers | Relay/lookup copies | Peer notify under DPA? |

DSAR erase/export tooling: [`dsar-operator-runbook.md`](dsar-operator-runbook.md).

## Art. 34 (users) — criteria (engineering gate)

Notify affected users **only** when counsel/ops judge **high risk** (e.g. confirmed exfiltration of ciphertext + identifiers enabling targeting). Prefer in-app / status channels without publishing `Sov_…` lists. Self-host operators notify their own users; project-hosted beta follows the hosted DPA checklist.

## Escalation owners

| Role | Channel |
|------|---------|
| On-call / ops | Incident ticket (no secrets) |
| Security findings tracker | [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6) |
| Legal / privacy notice copy | [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) |
| External security engagement | [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) / [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) |

## Related

- Retention GC: TASK-109 / `Db::cleanup_expired` (prekeys/OPKs/swarm/rate_limits)
- Sub-processors: [`sub-processor-dpa-checklist.md`](sub-processor-dpa-checklist.md)
- FEAT-063 legal pack; FEAT-079 remediation
