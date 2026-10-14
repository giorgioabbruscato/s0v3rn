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

- Message TTL: configurable; default paths use hours-scale expiry + cleanup job.
- Recovery vault: hard 24h TTL (FEAT-041).
- IPFS Large-tier: app-level unpin/delete; document pin TTL gaps (FEAT-049).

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

## Related

- `_config/security.md`, `_config/deployment.md`
- M6 pack: `_config/m6-launch-readiness-pack.md`
