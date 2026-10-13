# Verify notes — FEAT-047 / TASK-047 + ADR-002

**Date:** 2026-10-14  
**Status:** Done / ADR-002 **Accepted**

## Implementation

- `rusqlite` feature `bundled-sqlcipher-vendored-openssl` (workspace)
- `server::db::Db::open` applies SQLCipher `PRAGMA key` (`x'<hex>'`); wrong key → `DbError::WrongKey`
- `Db::migrate_from_plaintext` one-way soft-gap → encrypted `node.db`
- Column AEAD retained as defense in depth
- Client policy stub: `sovereign_storage::local_db::client_local_db_policy`
- Config/docs: `SOVEREIGN_DB_KEY_HEX`, `_config/deployment.md`

## Tests

```text
cargo test -p server          → 8 passed
cargo test -p sovereign-storage local_db → ok
```

## Gates

- `python3 scripts/validate_architecture.py` — PASS
- `python3 scripts/check_documentation.py` — PASS

## Security

No DB keys or PII in logs/notes. Production has no plaintext open fallback.
