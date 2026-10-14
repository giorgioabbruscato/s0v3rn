# Verify notes — TASK-095 local_auth biometric

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_local_auth_biometric.sh
cd mobile && flutter test test/biometric_gate_test.dart test/unlock_security_test.dart
```

## Device lab (human / soft gap)

1. Enroll fingerprint / Face ID on device.
2. Open unlock → **Use biometrics** → OS prompt appears.
3. Cancel → status offers PIN fallback; enter PIN → unseal succeeds.
4. Success biometric → UI still requires PIN (“Biometric OK — enter PIN to unseal”).
5. Confirm no path reaches home without PIN unseal after first-run identity exists.

## Product choice

Biometric-bound Keystore wrap **deferred** — PIN remains sole AEAD root.
