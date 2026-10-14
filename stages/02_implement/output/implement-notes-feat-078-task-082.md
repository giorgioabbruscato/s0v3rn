# Implement notes — TASK-082 / FEAT-078

- `server/src/abuse.rs`, `access_log.rs`, `[abuse]` config
- Rate limits on messages/federation/recovery/push/prekeys/swarm GET/gRPC
- Message store PoW + TTL/ciphertext/body caps; push max+TTL
- Tests: `api::abuse_tests::*`
