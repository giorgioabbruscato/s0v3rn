# DPIA / processing records (engineering pack — FEAT-063)

**Status:** Engineering pack ready for counsel. **Not** legal sign-off.  
**Counsel waiver:** [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)

## Processing activities (self-host + optional hosted beta)

| Activity | Data categories | Location | Purpose | Retention |
|----------|-----------------|----------|---------|-----------|
| Message store | Opaque ciphertext, swarm/routing metadata | Operator node DB (SQLCipher) | Relay / store-and-forward | TTL + purge job |
| Pre-keys | Public pre-key material | Node DB | Session setup | Until replaced / TTL |
| Recovery vault | Sealed recovery material | Node API | Temporary recovery | Hard 24h (FEAT-041) |
| IPFS Large-tier | Encrypted chunks / CIDs | Kubo peer (operator) | Large file relay | Unpin/delete path (FEAT-049) |
| Federation | Ciphertext / lookup metadata | Peer nodes | Multi-node delivery | Peer policy + TTL |
| Client identity | Sealed blob in OS keystore | End-user device | Unlock / identity | User-controlled |
| Device sync | Sealed sync records | Linked devices | Multi-device | Until revoked/superseded |

## Roles (engineering view)

- **End user:** controls device keys; primary controller of plaintext.
- **Node operator:** processes ciphertext + metadata for users who choose the node.
- **Project maintainers (this repo):** do not operate a mandatory central identity directory.

## Risk summary (for counsel)

| Risk | Mitigation in product |
|------|------------------------|
| Unauthorized plaintext access | E2EE; server holds ciphertext |
| PII in logs | Logging redaction rules (`gdpr-fadp-ops.md`) |
| Over-retention | TTLs, vault 24h, IPFS unpin |
| Cross-border transfer | Operator chooses host region; prefer EU/CH for those users |
| Subject access | Client-side export (mnemonic/sealed); operator deletes by user-controlled ids |

## Counsel checklist (human)

- [ ] Review this pack + `_config/gdpr-fadp-ops.md`
- [ ] Confirm roles/lawful basis language for public beta
- [ ] Approve or amend privacy notice for any hosted node
- [ ] Close [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) when signed off
