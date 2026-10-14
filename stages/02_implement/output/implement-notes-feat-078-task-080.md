# Implement notes — TASK-080 / FEAT-078

- `server/src/api/messages.rs` — owner bind, BOLA retrieve (`404` for foreign), `deletion_signature`
- `server/src/db.rs` — schema v4 `owner_id`, `get_messages_for_owner`, `message_meta`
- `server/src/main.rs` — signed message round-trip smoke
- Integration: `api::messages::tests::bola_matrix_a_vs_b`
