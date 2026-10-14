# Verify notes — TASK-099 integrity checker policy

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_integrity_policy.sh
cd mobile && flutter test test/integrity_policy_test.dart test/unlock_security_test.dart
```

## Policy

See `_config/security/integrity-policy.md`.

## Device lab (human / soft gap)

1. Boot rooted Android emulator / jailbroken iOS (lab only).
2. Confirm plugin returns `compromised` → `IntegrityFailScreen`.
3. On stock device with plugin ok → unlock proceeds.
4. Optional: build with `--dart-define=SOVEREIGN_INTEGRITY_POLICY=highRisk` and force plugin missing → fail closed.

## Residual

Heuristics are bypassable. PIN/AEAD/network remain primary controls.
