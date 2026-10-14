# Implement notes — TASK-106 (device-signed push)

## Touched

- `server/src/api/push.rs` — signed POST/DELETE, dual rate buckets, tests
- `server/src/push.rs` — owner mismatch guard, `unregister_device`
- Docs: TASK-106 Done, FEAT-072/079, ADR-003, deployment, roadmap, questionnaire, CHANGELOG

## Verify

```bash
cargo test -p server -- push
python3 scripts/validate_architecture.py && python3 scripts/check_documentation.py
```
