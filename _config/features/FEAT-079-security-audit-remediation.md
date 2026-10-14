# FEAT-079: Four-domain security audit remediation

**ID:** FEAT-079  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

The 2026-10-14 four-domain verify package (`stages/03_verify/output/security-audit-2026-10-14/`) found Critical/High gaps beyond the API-only hardening tracked in FEAT-078: lab SQLCipher keys and `.env` posture, incomplete DSAR/erasure vs premature GDPR claims, missing server PoW and access audit logs (with FEAT-078 rate caps), unauthenticated push registration, vulnerable `sharks`/`rustls`, thin CI secret/dep scanning, and privacy ops (breach appendix, retention, DPA). Operators need these closed before internet-facing or hosted-beta claims.

## Behavior

Happy path: non-lab nodes refuse sample DB keys; DSAR erase/export-by-proof covers node-held rows; message store rejects missing PoW and emits structured access logs; push registration requires device signature; Shamir and TLS crates are advisory-clean; PR CI runs `cargo audit` / `npm audit` / gitleaks; operator docs include breach clock, retention, and sub-processor checklist.

Edge cases: lab/dev profiles may keep sample keys with explicit `lab` flag; self-host docs must not claim Art. 15/20 operator completeness until TASK-105 Done; counsel [#8] remains human-owned for legal clearance.

## Architecture

Primarily `server/` (config, messages, push, DB cleanup), `crates/sovereign-crypto` (Shamir/`blahaj`), workspace `Cargo.toml` / `rustls`, root `.gitignore`, GitHub Actions / `scripts/security_scans.sh`, `_config/` privacy and deployment docs. Complements FEAT-078 (capability auth, recovery, prekeys, TLS/federation defaults).

## Public APIs / UI Surfaces

- Config fail-closed on sample `db_key_hex` / missing `SOVEREIGN_DB_KEY_HEX` (non-lab)
- DSAR erase/export-by-proof routes (Phase-4 aligned) or operator runbook if client-only export is the scoped claim
- Message store PoW field verification; structured access log lines (no bodies/tokens)
- Device-signed `POST /api/v1/devices/push`
- No new marketing GDPR ✅ without counsel

## Security and Privacy

Never log DB keys, guardian tokens, push tokens, ciphertext bodies, or private keys. DSAR proofs must not create a central PII registry. Retention jobs reduce linkability of long-lived `sovereign_id` bindings.

## Configuration, Limits, and TTLs

- Lab vs non-lab profile for DB key policy
- PoW difficulty / rate buckets coordinated with TASK-082
- Retention: SPK/prekey/swarm/rate_limit TTLs per Phase-4 intent
- Breach appendix 72h clock (Art. 33/34) as operator procedure

## Testing

Integration: sample key → refuse start; unsigned push → `401`; store without PoW → `400`/`429`; erase fan-out removes prekeys/swarm/OPKs/push; `cargo audit` clean for RUSTSEC-2024-0398. See child TASK test plans.

## Related Documents

- ADRs: `_config/architecture-decisions.md` §4.3; ADR-003 (wake-only push)
- Audit: `stages/03_verify/output/security-audit-2026-10-14/` (00–04)
- Companion: FEAT-078 (API authz/TLS/federation); FEAT-063 (legal pack / counsel #8)
- Phase: `_config/phases/04_PHASE_4_SERVER_DATABASE.md`
- Tasks: TASK-104 … TASK-110 (new); P0 authz/TLS via TASK-078 … TASK-085
- Index: `_config/sprints/15_SECURITY_AUDIT_TASKS.md`
- Done: TASK-104…110 (lab key, DSAR, signed push, blahaj/rustls, CI scans, privacy ops, `.env.example`/docs)
- Changelog: Unreleased items referencing FEAT-079 / TASK-104…110
- Runbook: `_config/privacy/dsar-operator-runbook.md`
- Privacy ops: `_config/privacy/breach-notification-appendix.md`, `sub-processor-dpa-checklist.md`
- Scans: `_config/security-scans.md`
- Env: [`.env.example`](../../.env.example)


## How to Operate / Debug

After promote: re-run executive-summary P0 checklist before public bind. Failed starts must name missing `SOVEREIGN_DB_KEY_HEX` / TLS/auth flags. Access logs go to operator journald only. Counsel [#8] gates compliance marketing independently of engineering Done.
