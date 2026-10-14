# Implement notes — TASK-081 / FEAT-078

- `server/src/api/prekeys.rs` — `signature` verify, identity↔sovereign bind, consume_opk after PoP
- Canonical: `UPLOAD|{sovereign_id}|{sha256(bundle)}|{opk|-}`
- Tests: `forged_upload_rejects_signed_accepts`, `unsigned_consume_opk_rejected`, `identity_sovereign_mismatch_rejects`
