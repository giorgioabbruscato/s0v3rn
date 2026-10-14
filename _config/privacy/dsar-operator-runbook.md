# DSAR operator runbook (TASK-105)

**Audience:** `sovereign-node` operators  
**Not legal advice.** Counsel sign-off remains human-owned ([#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) / FEAT-063).

## What the node holds

Opaque ciphertext, prekey bundles, swarm assignments, used-OPK markers, and optional push device tokens bound to a `Sov_…` id. **No** email/phone/name directory.

## Proof required

Subject must prove possession of the identity key via TASK-078 capability headers on:

| Action | Route |
|--------|--------|
| Erase (Art. 17 engineering) | `POST /api/v1/dsar/erase` body `{ "sovereign_id": "Sov_…" }` — capability id **must** equal `sovereign_id` |
| Node-held export | `GET /api/v1/dsar/export` — returns rows for the verified capability id only |

## Erase steps

1. Subject (or operator acting with subject’s signed request) calls erase with valid capability envelope.
2. Node deletes: messages with `owner_id` = subject, prekeys, used OPKs, swarm_assign, push regs with matching `owner_id`.
3. Response receipt: `subject_hash` (SHA-256 of `sovereign_id`) + row counts. **Do not** create a long-lived identity registry from receipts; retain hashes/counts only if your policy requires erasure evidence.
4. Confirm subject’s **client** also wipes local sealed identity / mnemonic backup (operator cannot).

## Access / portability (Art. 15 / 20)

| Scope | Where |
|-------|--------|
| Node-held opaque rows | `GET /api/v1/dsar/export` (ciphertext hex, prekeys, swarm, OPK ids) |
| Complete identity / contact / message plaintext portability | **Client-only**: mnemonic + sealed device backup. Operators must **not** claim Art. 15/20 completeness from the node API alone. |

## Marketing / hosted-beta gate

Do not advertise “delete my data” / Art. 15–20 completeness for hosted beta until this engineering path is live **and** counsel [#8] clears legal copy.

## Related

- FEAT-079 / TASK-105; FEAT-078 capability auth; `_config/gdpr-fadp-ops.md`
- Phase-4 §4.5 (routes aligned to `/api/v1/dsar/*` for erase/export)
