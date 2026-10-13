# FEAT-013: End-to-end verification flow (keys → UI → cross-platform vectors)

**ID:** FEAT-013  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Task 2.5 requires connecting identity key material to the verification UI and proving emoji/checksum match across platforms. Without shared golden vectors from Rust, Flutter fixtures could drift from `SafetyNumber`.

## Behavior

Happy path: Rust generates pairwise safety numbers for fixed verifying-key fixtures and exports golden JSON. Flutter `RustVectorVerificationBridge` loads those vectors (or embeds the same constants) so two “devices” comparing the same key pair show identical emoji+digits. QR encode/decode of verifying keys feeds the verification screen. Automated tests cover iOS/Android target builds when SDKs exist; widget tests remain the CI gate.

Out of scope for automated CI: physical lighting lab for camera QR, 5-person user study (documented as manual checklist).

## Architecture

- `crates/sovereign-crypto` test or `examples`/script emits vectors → `mobile/assets/safety_vectors.json`
- Flutter bridge reads asset; VerificationScreen already consumes bridge
- No Dart crypto

## Public APIs / UI Surfaces

- `RustVectorVerificationBridge` in Flutter
- Shared vector schema: `{ local_vk_b64, peer_vk_b64, emoji: [...], digits }`

## Security and Privacy

Fixtures use synthetic keys only. No PII. Vectors are public-key derived.

## Configuration, Limits, and TTLs

None.

## Testing

- Rust test writes/validates vector file contents
- Flutter loads vectors and asserts UI match
- `flutter build apk` / `ios --no-codesign` when toolchains present

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1 Modular Monolith / Flutter + Rust FFI)
- Phase / sprint: `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.5; FEAT-008, FEAT-011
- Tasks: TASK-013
- Changelog: Unreleased item referencing FEAT-013

## How to Operate / Debug

1. `cargo test -p sovereign-crypto safety_vectors`
2. `cd mobile && flutter test`
3. Optional: `flutter build apk` / `flutter build ios --no-codesign`
