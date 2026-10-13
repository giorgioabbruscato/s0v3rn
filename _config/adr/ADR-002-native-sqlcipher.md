## ADR-002: Native SQLCipher replaces AEAD-column soft gap

**Date:** 2026-10-13  
**Status:** Proposed  
**Deciders:** SovereignChat maintainers  

Status values: Proposed | Accepted | Rejected | Deprecated

### Context

Historical ADR §2.3 (`_config/architecture-decisions.md`) accepts **SQLite + SQLCipher** for encryption at rest. Sprint 6 (FEAT-036–043) shipped a portable bundled SQLite path with **app-level AEAD on sensitive columns** and documented native SQLCipher as an explicit soft gap. That workaround closes functional acceptance but does not match the Accepted database decision: page-level encryption, key management at open, and a single encryption story for operators.

Client local DB paths in Phase 5 should follow the same decision once server lands native SQLCipher. Related: FEAT-037 (schema/migrations/AEAD seal), FEAT-047 / TASK-047 (this ADR’s implementation vehicle).

### Decision

1. **Server (and later client local DB)** open SQLite via a **native SQLCipher-compatible** driver (or equivalent encrypted SQLite such as `sqlx` + SQLCipher / `rusqlite` with SQLCipher feature). The database file is encrypted at rest with a key supplied at open time (config/env/secret store)—not only column-level AEAD on a plaintext DB file.
2. **Migration:** provide a documented one-way (or staged) migration from the AEAD-column soft-gap schema to SQLCipher-backed storage. Existing sealed column bytes may remain sealed for defense in depth where useful, but the soft-gap “plaintext SQLite + AEAD columns only” path is no longer the production default.
3. **Crypto purity:** key material derivation for the DB key stays outside UI; `sovereign-crypto` remains a leaf and does not own SQLCipher bindings. Server/`sovereign-storage` own open, migrate, and pool lifecycle.
4. **Tests:** unit/integration prove open-with-wrong-key fails, migrate path works, and no PII appears in logs.

### Consequences

| Positive | Negative | Neutral |
|----------|----------|---------|
| Aligns implementation with Accepted §2.3 | Native build deps (SQLCipher / OpenSSL) complicate CI and Docker | Column AEAD may remain as optional defense in depth |
| Operators get a single encrypted DB file story | Migration from Sprint 6 DBs must be tested and documented | Client Phase 5 can reuse the same decision |
| Closes Sprint 6 storage soft gap for M6 | Feature-flag or dual-path briefly during migration | Does not change E2EE message crypto |

### Alternatives Considered

| Option | Pros | Cons | Why Rejected |
|--------|------|------|--------------|
| Keep AEAD-column only permanently | No native deps | Contradicts Accepted SQLCipher ADR; weak file-level story | Rejected |
| Switch to PostgreSQL + TDE | Mature ops | Violates single-file / no external DB decision | Rejected for this ADR |
| Application-only file encryption wrapper | Fewer SQLCipher build issues | Custom crypto surface; harder tooling | Rejected vs SQLCipher |

### References

- `_config/architecture-decisions.md` §2.3 Database (SQLite + SQLCipher)
- `_config/architecture.md`
- `_config/security.md`
- FEAT-037, FEAT-047, TASK-047
- Soft-gap notes on FEAT-036–043 (AEAD columns)
