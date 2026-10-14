# Sub-processor / DPA checklist (TASK-109 / PRIV-006)

**Gate:** Complete this checklist **before** enabling live FCM/APNs or operating a **project-hosted** beta node.  
**Legal status:** Checklist + engineering inventory only. Binding DPA/SCC terms → counsel [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8).

Self-host operators who never enable cloud push and never send user data to the project may N/A most rows; still document any IPFS peer and federation peers they run.

## Inventory

| Vendor / role | Purpose | Data shared | DPA / SCC needed? | Deletion / invalidate path | Residency notes | Owner |
|---------------|---------|-------------|-------------------|----------------------------|-----------------|-------|
| Google FCM | Wake-only push | Opaque device token; **no** message plaintext (ADR-003) | Yes before live FCM | Unregister / DSAR erase clears directory; invalidate token at FCM | Google infra | Ops + counsel |
| Apple APNs | Wake-only push | Opaque device token; no plaintext | Yes before live APNs | Same as FCM | Apple infra | Ops + counsel |
| Project-hosted `sovereign-node` | Optional beta relay | Ciphertext, prekeys, swarm metadata, push directory | Controller–processor terms with users | DSAR erase/export; TTL GC (TASK-109) | Choose EU/CH when serving those users | Ops + counsel |
| Operator IPFS / Kubo | Large-tier ciphertext | Encrypted blobs / CIDs | Operator policy / contract | `pin/rm` / delete API (FEAT-049) | Operator-chosen | Node operator |
| Federated peer nodes | Relay / lookup | Ciphertext; `sovereign_id` in lookup | Peer DPA + TASK-085 `peer_keys` (handshake `dpa_accepted` is **not** a legal DPA) | Peer TTL / manual purge | Peer-chosen | Both operators |
| GitHub (source/CI) | Dev artifacts | No end-user message PI by design | Org GitHub DPA | N/A for product DSAR | GitHub infra | Maintainers |
| Hosting provider (VPS/cloud) | Node VM / disk | Encrypted DB volume, logs | Provider DPA | Disk wipe / key destroy | Region pin | Ops |

## Pre-enable checklist (live push or hosted beta)

- [ ] Sub-processor list published to users (or privacy notice URL) — counsel [#8]
- [ ] DPA / SCCs / adequacy path reviewed for FCM and/or APNs if enabled
- [ ] Hosted-node processor terms drafted if the project runs the node
- [ ] Token unregister + DSAR erase exercised in staging (`POST /api/v1/devices/push` delete; `/api/v1/dsar/erase`)
- [ ] Breach appendix owners assigned ([`breach-notification-appendix.md`](breach-notification-appendix.md))
- [ ] Retention GC confirmed running (`cleanup_expired` hourly; see [`../gdpr-fadp-ops.md`](../gdpr-fadp-ops.md))
- [ ] No plaintext message bodies or PINs in provider payloads (ADR-003 allowlist)

## Explicit non-claims

Shipping this checklist does **not** mean counsel signed DPAs or that live push/hosted beta is authorized. Human [#8]/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) remain.

## Related

- FEAT-072 wake-only push; FEAT-063 legal pack; FEAT-079 TASK-109
- Deployment: `_config/deployment.md`
