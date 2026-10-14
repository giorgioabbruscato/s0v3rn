# Implement notes — TASK-078 / FEAT-078

- `server/src/api/capability_auth.rs` — envelope verify, middleware, helpers
- `server/src/nonce_cache.rs` — replay store
- `server/src/api/mod.rs` — protected router layer; health excluded
- `server/src/api/swarm.rs` — rotate identity bind when require=true
- `server/src/config.rs` — `CapabilityAuthConfig` + non-lab fail-closed
- Integration: `capability_auth_rejects_unsigned_and_accepts_valid` in `main.rs`
