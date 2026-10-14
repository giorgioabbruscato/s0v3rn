# FEAT-047: Native SQLCipher storage encryption

**ID:** FEAT-047  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 6 stored data in portable SQLite with app-level AEAD on sensitive columns, documenting native SQLCipher as a soft gap. Architecture already Accepted SQLite + SQLCipher. Closing the gap gives operators true encryption-at-rest for the DB file and unblocks M6 storage readiness.

## Behavior

Happy path: `sovereign-node` opens its DB with a SQLCipher-compatible encrypted SQLite; migrations run against the encrypted file; wrong DB key fails open; documented migration from AEAD-column soft-gap DBs succeeds; tests cover open/migrate/wrong-key. Client local DB path in Phase 5 follows the same decision (implement server first; client wiring may be stubbed or follow-up if not yet present).

Edge cases:

- Missing DB key in production config → refuse to start (no silent plaintext fallback in prod).
- Corrupt/wrong-key file → clear error; no PII in logs.
- Dev/test may use an explicit test key or encrypted in-memory/temp DB—never log the key.

## Architecture

Per **ADR-002** (`_config/adr/ADR-002-native-sqlcipher.md`). Server DB module (`server/src/db.rs` and related) and/or `sovereign-storage` own pool open + migrate. `sovereign-crypto` stays a leaf (no SQLCipher binding). Aligns with `_config/architecture-decisions.md` §2.3.

## Public APIs / UI Surfaces

- DB open APIs take encryption key material from config/env (e.g. `SOVEREIGN_DB_KEY` or documented secret path)
- Migration CLI or startup migrate path documented in operate section
- Errors: `DbOpenError` / wrong key / migrate failure (names illustrative)

## Security and Privacy

- DB file encrypted at rest via SQLCipher (or equivalent).
- Never log DB keys, message plaintext, or PII.
- Column-level AEAD may remain as defense in depth but is not a substitute for native encryption in production.

## Configuration, Limits, and TTLs

- Document key source (env/secret mount); rotation procedure high-level.
- Existing message/recovery TTLs unchanged.

## Testing

- Unit/integration: open with correct key; reject wrong key; migrate from soft-gap fixture
- `cargo test -p server` (and storage crate tests as applicable)
- Coverage expectations per harness

## Related Documents

- ADRs: **ADR-002** (native SQLCipher); `_config/architecture-decisions.md` §2.3
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.4
- Tasks: TASK-047
- Supersedes soft-gap on FEAT-036–043 (forward ref; do not rewrite Done FEATs in this pass)
- Changelog: Unreleased item referencing FEAT-047 (on implementation)
- Mobile Auto Backup: TASK-091 sets `allowBackup=false` and excludes `domain="database"`;
  when a client SQLCipher DB lands, keep files under app `databases/` so exclusions apply
- Mobile chat/safety durable path (TASK-097): Keystore/Keychain-sealed ciphertext-only
  blobs until Flutter SQLCipher (`local.db` per `sovereign_storage::local_db`) is wired;
  native SQLCipher binding remains a soft gap — no plaintext message bodies at rest either way

## How to Operate / Debug

1. Set DB key via documented env/secret; start node; confirm encrypted file on disk.
2. Backup/restore encrypted DB file with key held offline.
3. On open failure, verify key and file path; do not disable encryption to “debug prod.”
