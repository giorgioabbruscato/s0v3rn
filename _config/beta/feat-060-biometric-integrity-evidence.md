# FEAT-060 — Biometric + integrity evidence (beta cohort ops)

**Feature:** FEAT-060 / TASK-060 (+ TASK-095 biometric, TASK-099 integrity policy)  
**Audience:** beta operators (no PII)

## Capability matrix

| Platform | Biometric path | Integrity path | Secure-element sealed store | CI |
|----------|----------------|----------------|-------------------------------|-----|
| Android | `HostBiometricGate` → `local_auth` OS prompt (`FlutterFragmentActivity`) | `IntegrityPlugin` heuristics via `sovereign.integrity` + [policy](../security/integrity-policy.md) | `SovereignSecureStorage` / Keystore (TASK-094) | Fixture gates |
| iOS | Same → Face ID / Touch ID (`NSFaceIDUsageDescription`) | Jailbreak heuristics + same policy | Keychain (FEAT-051) | Fixture gates |
| Simulator / CI | [FixtureBiometricGate] | [FixtureIntegrityChecker] | Memory store in tests | `./scripts/biometric_integrity_smoke.sh` |

## Integrity policy (TASK-099)

| Policy | `unknown` | `compromised` |
|--------|-----------|---------------|
| **standard** (default) | Soft-warn + ack (`IntegrityUnknownScreen`) | Hard block |
| **highRisk** | Hard block | Hard block |
| **lab** | Allow (CI) | Hard block when fixture says so |

Dart-define: `SOVEREIGN_INTEGRITY_POLICY=standard|highRisk|lab`  
Details: [`../security/integrity-policy.md`](../security/integrity-policy.md)

## Soft SDK gaps (host / CI)

- **CI:** no OS biometric / rooted hardware — fixtures prove UX + PIN unseal + policy branches.
- **Device lab (human):** enroll biometric; rooted emulator → `IntegrityFailScreen`.
- Heuristics are **bypassable** (residual) — PIN/AEAD remain primary.
- Soft gap does **not** waive PIN / Keychain sealed-blob path (FEAT-051 / TASK-087).
- Play Integrity / DeviceCheck not wired (future / soft gap).
- Phase 5 matrix (TASK-103): biometric / integrity rows are **🟡 soft gap** until device-lab; Auto-Wipe remains **⬜** product-gated — see [`../phases/05_PHASE_5_CLIENT_SYSTEMS.md`](../phases/05_PHASE_5_CLIENT_SYSTEMS.md) §5.5.

## Key hierarchy (Phase 5 / ADR-001) — invariant

1. OS secure element / Keystore holds **opaque sealed identity blob** only.
2. Biometric authenticates the **session gate** (optional UX via `local_auth`, `biometricOnly: true`).
3. PIN derives/unlocks Rust AEAD (`IdentityFfiBridge.unseal`) — never logged; **never skipped**.
4. Biometric-bound Keystore wrap **not** enabled (product choice / TASK-095) — PIN remains sole AEAD root.
5. Compromised integrity → hard block (`IntegrityFailScreen`); no unlock.
6. Unknown integrity → policy (standard ack / highRisk block) — never silent open on standard.

## Beta cohort ops checklist (no PII)

- [x] CI smoke green: `./scripts/biometric_integrity_smoke.sh`
- [x] Integrity fail copy reviewed (no PII, clear remediation)
- [x] PIN fallback path exercised in widget tests
- [x] `local_auth` wired (`./scripts/check_local_auth_biometric.sh`)
- [x] Integrity policy + host plugin (`./scripts/check_integrity_policy.sh`)
- [ ] Device-lab: enroll biometric on one Android + one iOS device (human)
- [ ] Device-lab: rooted emulator shows fail screen (human)

## Commands

```bash
./scripts/biometric_integrity_smoke.sh
./scripts/check_local_auth_biometric.sh
./scripts/check_integrity_policy.sh
cd mobile && flutter test test/unlock_security_test.dart test/biometric_gate_test.dart test/integrity_policy_test.dart
```
