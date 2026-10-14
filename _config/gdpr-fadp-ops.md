# GDPR / Swiss FADP operator notes (public beta)

**Audience:** self-host operators of `sovereign-node`  
**Scope:** engineering defaults for FEAT-052 readiness. **Not** a substitute for legal counsel ([#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)).

## Data minimization (by design)

- No accounts, emails, phone numbers, or real-name directories in the protocol.
- Server stores **ciphertext blobs**, swarm metadata, pre-key material, and federation peer status — not message plaintext.
- Identity private keys stay on client devices (Keychain/Keystore / OS keyring); sealed blobs only.

## Lawful basis / roles (operator checklist)

| Role | Note |
|------|------|
| End user | Controller of their device keys and contacts |
| Node operator | Processor of opaque ciphertext + routing metadata for users who choose their node |
| Federated peer | Same — ciphertext / home-server lookups only |

Operators must publish their own privacy notice if they offer a public node. This repo does not collect telemetry by default.

## Retention / TTLs

Hourly `Db::cleanup_expired` (TASK-109 / PRIV-008) purges:

| Data | Default retention | Notes |
|------|-------------------|-------|
| Messages | Per-message `expires_at` | Configurable store TTL |
| Recovery vaults | 24h or after retrieve | FEAT-041 |
| Prekey bundles (SPK) | **7 days** from `updated_at` | Phase-4 Signed Pre-Keys; clients must re-upload |
| Used OPK markers | **7 days** from `used_at` | Same window as SPK; preserves short-term replay defense |
| Swarm assignments | **7 days** from `updated_at` | Stale routing metadata GC |
| Rate-limit buckets | **24 hours** from `window_start` | Vacuum only; does not weaken in-window limits |
| IPFS Large-tier | App unpin/delete | Pin TTL gaps: FEAT-049 |

Online X3DH needs a fresh SPK/OPK upload within the 7-day window — document for operators before blaming “missing prekeys” after GC.

## Logging (no PII)

- Allowed: counters, byte lengths, HTTP status, peer URL host (not sovereign IDs at info).
- Forbidden: PIN, mnemonic, sealed blob hex, message plaintext, contact lists.
- Federation target: `sovereign_node::federation` — see FEAT-050.

## Data subject requests

See **`_config/privacy/dsar-operator-runbook.md`** (TASK-105).

Because the design avoids PII directories:

1. **Erase:** `POST /api/v1/dsar/erase` with capability proof matching `sovereign_id` (fan-out: messages, prekeys, OPKs, swarm, push).
2. **Node-held access:** `GET /api/v1/dsar/export` (opaque rows only).
3. **Full Art. 15/20 portability:** client mnemonic / sealed backup — operators must not claim completeness from the node API.
4. Never invent a central user registry; erasure receipts use `subject_hash` + counts only.
5. Legal marketing copy remains blocked on counsel [#8].

## Cross-border / Switzerland

Swiss FADP principles mirrored: proportionality, purpose limitation, security of processing. Prefer EU/CH hosting for public beta nodes when offering service to those users.

## Breach notification

See **`_config/privacy/breach-notification-appendix.md`** (Art. 33 72h clock / Art. 34 criteria). Counsel [#8] owns notice wording.

## Sub-processors / DPA

See **`_config/privacy/sub-processor-dpa-checklist.md`** before live FCM/APNs or project-hosted nodes (PRIV-006).

## Related

- `_config/security.md`, `_config/deployment.md`
- Privacy: `_config/privacy/` (DSAR, breach, DPA checklist)
- M6 pack: `_config/m6-launch-readiness-pack.md`
