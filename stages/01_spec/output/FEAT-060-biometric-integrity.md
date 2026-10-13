# FEAT-060: Mobile biometric + integrity gates

**ID:** FEAT-060  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Sprint 9 Task 9.4: biometric unlock on supported devices plus jailbreak/root integrity gates with clear fail UX and PIN/secure-element fallback.

## Behavior

Happy path: integrity OK → optional biometric → PIN unseals sealed identity via Rust FFI; integrity fail blocks with clear copy; PIN fallback when biometrics unavailable.

## Architecture

- `mobile/lib/security/` — `BiometricGate`, `DeviceIntegrityChecker`, `UnlockController`, `UnlockScreen`, `IntegrityFailScreen`, `GatedHome`
- Crypto remains in Rust FFI (`IdentityFfiBridge`); secure-element store = FEAT-051 Keychain/Keystore
- Soft gap: host MethodChannels (`sovereign.biometric` / `sovereign.integrity`) for device-lab plugins; CI uses fixtures

## Public APIs / UI Surfaces

Unlock sheet, integrity fail screen, app entry via `GatedHome`.

## Security and Privacy

No biometric templates leave the device; integrity signals are local; never log PIN or sealed blobs.

## Configuration, Limits, and TTLs

See capability matrix in `_config/beta/feat-060-biometric-integrity-evidence.md`.

## Testing

- `mobile/test/unlock_security_test.dart`
- `./scripts/biometric_integrity_smoke.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`, ADR-001
- Tasks: TASK-060
- Evidence: `_config/beta/feat-060-biometric-integrity-evidence.md`
- Roadmap Task 9.4

## How to Operate / Debug

1. `./scripts/biometric_integrity_smoke.sh`
2. Device lab: wire host plugins; never claim CI covers OS biometrics.
