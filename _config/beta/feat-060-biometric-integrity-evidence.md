# FEAT-060 — Biometric + integrity evidence (beta cohort ops)

**Feature:** FEAT-060 / TASK-060 (+ TASK-095 biometric wiring)  
**Audience:** beta operators (no PII)

## Capability matrix

| Platform | Biometric path | Integrity path | Secure-element sealed store | CI |
|----------|----------------|----------------|-------------------------------|-----|
| Android | `HostBiometricGate` → `local_auth` OS prompt (`FlutterFragmentActivity`) | Host `sovereign.integrity` → root signals on device lab | `SovereignSecureStorage` / Keystore (TASK-094) | Fixture gates |
| iOS | Same → Face ID / Touch ID (`NSFaceIDUsageDescription`) | Jailbreak signals on device lab | Keychain (FEAT-051) | Fixture gates |
| Simulator / CI | [FixtureBiometricGate] | [FixtureIntegrityChecker] | Memory store in tests | `./scripts/biometric_integrity_smoke.sh` |

## Soft SDK gaps (host / CI)

- **CI:** no OS biometric hardware — fixtures + fake `LocalAuthDriver` prove UX + PIN unseal + no silent success.
- **Device lab (human):** enroll biometric; confirm OS prompt; cancel → PIN; success still requires PIN for AEAD unseal.
- Soft gap does **not** waive PIN / Keychain sealed-blob path (FEAT-051 / TASK-087).

## Key hierarchy (Phase 5 / ADR-001) — invariant

1. OS secure element / Keystore holds **opaque sealed identity blob** only.
2. Biometric authenticates the **session gate** (optional UX via `local_auth`, `biometricOnly: true`).
3. PIN derives/unlocks Rust AEAD (`IdentityFfiBridge.unseal`) — never logged; **never skipped**.
4. Biometric-bound Keystore wrap **not** enabled (product choice / TASK-095) — PIN remains sole AEAD root.
5. Compromised integrity → hard block (`IntegrityFailScreen`); no unlock.

## Beta cohort ops checklist (no PII)

- [x] CI smoke green: `./scripts/biometric_integrity_smoke.sh`
- [x] Integrity fail copy reviewed (no PII, clear remediation)
- [x] PIN fallback path exercised in widget tests
- [x] `local_auth` wired (`./scripts/check_local_auth_biometric.sh`)
- [ ] Device-lab: enroll biometric on one Android + one iOS device (human)
- [ ] Device-lab: confirm compromised signal shows fail screen (human / optional)

## Commands

```bash
./scripts/biometric_integrity_smoke.sh
./scripts/check_local_auth_biometric.sh
cd mobile && flutter test test/unlock_security_test.dart test/biometric_gate_test.dart
```
