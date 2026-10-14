# Implement notes — TASK-079 / FEAT-078

- Integrated parallel WIP on `server/src/db.rs` + `server/src/api/recovery.rs`
- Schema v3: `guardian_hash`; `INSERT` only (Conflict); `take_vault(id, token)` + `ct_eq_32`
- API: `X-Sovereign-Guardian-Token`; mint short vault ids; tests in `recovery.rs` + db unit tests
