# Flutter FFI contract — identity (Sprint 1 → M5)

Documents the Dart ↔ Rust boundary for identity APIs (FEAT-007 / FEAT-051).

**M5 + TASK-087 status:** `mobile/lib/identity/` implements sealed-blob persistence via
iOS Keychain / Android Keystore (`flutter_secure_storage` plugin) and an
`IdentityFfiBridge` surface matching the table below. Production entry uses
`NativeIdentityFfi` / `IdentityFfiBridge.forApp()` — **release fails closed** when the
native plugin is missing (no silent fixture). CI/debug may still inject
`FixtureIdentityFfi`.

**Native link (TASK-087 Done with soft gap):**
- **Android:** MethodChannel `sovereign.identity` → Kotlin `SovereignCryptoPlugin` →
  `libsovereign_mobile_ffi.so` (JNI) → `sovereign-crypto` AEAD. Rebuild with
  `./scripts/build_mobile_ffi.sh --android` (NDK + cargo-ndk).
- **iOS soft gap:** full Xcode required; this host/CLT cannot link. Channels register
  and return `NATIVE_MISSING` until CI `.github/workflows/mobile-ffi.yml` builds
  `libsovereign_mobile_ffi.a` and the Swift plugin calls the C ABI.

**Secure persistence (TASK-094):** `SecureSealedStore` uses
`SovereignSecureStorage` — Android Keystore RSA-OAEP + AES-GCM (explicit
`flutter_secure_storage` v11 options), iOS `first_unlock_this_device`. See
`_config/secure-storage-migration.md`.

## Rules

1. All cryptography runs in Rust (`sovereign-crypto`). Dart holds only:
   - `public_id` (`String`)
   - opaque sealed blobs (`Uint8List`)
   - UI strings for PIN entry / mnemonic display (never written to app logs)
2. Do **not** use Dart crypto libraries (`pointycastle`, `ed25519_edwards`, `pinenacl`, `tweetnacl`, etc.—blocked by `scripts/validate_architecture.py`).
3. Persistence backends implement Rust `IdentityKeyStore`:
   - Desktop today: `OsKeyringStore` / `MemoryIdentityStore` (`sovereign-storage`)
   - Mobile later: iOS Keychain / Android Keystore plugins calling the same trait via FFI
4. Errors crossing FFI must be **codes + safe messages**, never secret material.

## Suggested FFI surface (names illustrative)

| FFI function | Rust | Dart sees |
|--------------|------|-----------|
| `identity_generate` | `Identity::generate` | `public_id` + opaque handle or immediately sealed blob |
| `identity_seal_with_pin` | `Identity::seal_with_pin` | `Uint8List` sealed bytes |
| `identity_unseal_with_pin` | `Identity::unseal_with_pin` | `public_id` (+ session handle in Rust) |
| `identity_to_mnemonic` | `Identity::to_mnemonic` | `String` (sensitive—secure UI only) |
| `identity_from_mnemonic` | `Identity::from_mnemonic` | `public_id` / sealed |
| `identity_split_shares` | `Identity::split_shares` | list of opaque share bytes (or guardian-sealed) |
| `identity_seal_share` | `Identity::seal_share` | sealed guardian share bytes |
| `identity_open_share` | `Identity::open_share` | share bytes (guardian device only) |
| `vault_deposit` / `vault_try_recover` | `RecoveryVault` | status / `public_id` |
| `store_save` / `store_load` / `store_delete` | `IdentityKeyStore` | ok / sealed bytes / not-found |

Prefer **short-lived Rust-owned handles** for `Identity` over exporting raw key bytes to Dart.

## Error mapping

| Rust | FFI code (example) | User-facing |
|------|--------------------|-------------|
| `CryptoError::AeadFailed` | `AEAD_FAILED` | Unlock failed |
| `CryptoError::InvalidMnemonic` | `INVALID_MNEMONIC` | Recovery phrase invalid |
| `CryptoError::ShareRecoveryFailed` | `SHARE_RECOVERY_FAILED` | Not enough shares |
| `CryptoError::VaultUnavailable` | `VAULT_UNAVAILABLE` | Recovery window expired |
| `StorageError::NotFound` | `NOT_FOUND` | No saved identity |
| `StorageError::Backend` | `BACKEND` | Keystore unavailable |

Never attach PIN, mnemonic, or hex key material to the FFI error payload.

## Ownership and zeroize

- Rust frees/zeroizes identity material when the handle is dropped or after seal.
- Dart must overwrite mnemonic `String` buffers after backup UI dismisses (best-effort; primary control remains “do not log”).

## Deferred (explicitly out of Sprint 1.6)

- Generating Flutter plugin scaffolding (`mobile/`)
- Biometric prompt UI
- Network guardian protocol / server-side vault
- WASM web bindings (emergency web client has separate ADRs)

## Related

- ADR-001, FEAT-003 (desktop keystore), FEAT-007
- `_config/crypto-security.md`
- `_config/architecture-decisions.md` (Flutter + Rust FFI client stack)
