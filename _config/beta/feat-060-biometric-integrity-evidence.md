# FEAT-060 — Biometric + integrity evidence (beta cohort ops)

**Feature:** FEAT-060 / TASK-060  
**Audience:** beta operators (no PII)

## Capability matrix

| Platform | Biometric path | Integrity path | Secure-element sealed store | CI |
|----------|----------------|----------------|-------------------------------|-----|
| Android | Host MethodChannel `sovereign.biometric` → wire `local_auth` (or equiv.) on device lab | Host `sovereign.integrity` → root signals on device lab | `flutter_secure_storage` / Keystore (FEAT-051) | Fixture gates |
| iOS | Same channel → Face ID / Touch ID on device lab | Jailbreak signals on device lab | Keychain (FEAT-051) | Fixture gates |
| Simulator / CI | [FixtureBiometricGate] | [FixtureIntegrityChecker] | Memory store in tests | `./scripts/biometric_integrity_smoke.sh` |

## Soft SDK gaps (host / CI)

- **CI:** no OS biometric or root detectors — fixtures prove UX + PIN unseal + integrity fail screen.
- **Host device lab:** wire platform plugins behind existing MethodChannel names; do not reimplement crypto in Dart.
- Soft gap does **not** waive PIN / Keychain sealed-blob path (already Done via FEAT-051).

## Key hierarchy (Phase 5 / ADR-001)

1. OS secure element / Keystore holds **opaque sealed identity blob** only.
2. Biometric authenticates the **session gate** (optional UX).
3. PIN derives/unlocks Rust AEAD (`IdentityFfiBridge.unseal`) — never logged.
4. Compromised integrity → hard block (`IntegrityFailScreen`); no unlock.

## Beta cohort ops checklist (no PII)

- [x] CI smoke green: `./scripts/biometric_integrity_smoke.sh`
- [x] Integrity fail copy reviewed (no PII, clear remediation)
- [x] PIN fallback path exercised in widget tests
- [ ] Device-lab: enroll biometric on one Android + one iOS device (human)
- [ ] Device-lab: confirm compromised signal shows fail screen (human / optional)

## Commands

```bash
./scripts/biometric_integrity_smoke.sh
cd mobile && flutter test test/unlock_security_test.dart
```
