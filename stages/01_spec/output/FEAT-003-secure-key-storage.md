# FEAT-003: Secure identity key storage

**ID:** FEAT-003  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Users must keep their identity across app restarts without writing raw private keys to disk. Without seal-at-rest and OS-backed persistence, device compromise or simple file theft exposes the account.

## Behavior

Happy path: after unlock (PIN-derived `MasterKey`), the app seals the identity master entropy with AES-256-GCM, stores the opaque blob via `IdentityKeyStore`, and later loads + unseals to restore the same `public_id`.

Failure: wrong PIN/master key → AEAD open fails with a typed error (no key material in the message). Missing store entry → not-found error. Expired or wiped OS keychain entry behaves as missing.

## Architecture

- Seal/unseal: `crates/sovereign-crypto` (`MasterKey`, `SealedIdentity`)
- Persist: `crates/sovereign-storage` (`IdentityKeyStore`, `MemoryIdentityStore`, `OsKeyringStore`)
- Per ADR-001

Data flow: Identity → seal(MasterKey) → store(public_id, bytes) → load → unseal → Identity.

Dependencies: `chacha20poly1305` or `aes-gcm`, `argon2`/`pbkdf2` for PIN→MasterKey; `keyring` in storage only.

## Public APIs / UI Surfaces

```rust
let key = MasterKey::derive_from_pin("pin", &salt)?;
let sealed = identity.seal(&key)?;
store.save(identity.public_id(), &sealed)?;
let sealed = store.load(public_id)?;
let restored = Identity::unseal(&sealed, &key)?;
```

Errors: crypto AEAD/KDF failures; storage not-found / backend errors. Never include secrets in `Display`.

## Security and Privacy

CSPRNG nonces; constant-time PIN verify where applicable; no logging of PIN, master key, or sealed plaintext. Sealed blobs are not plaintext keys but still sensitive.

## Configuration, Limits, and TTLs

PIN KDF parameters documented in rustdoc (fixed v1 params). No network TTL.

## Testing

Unit tests for seal round-trip and wrong-key failure in crypto; memory store round-trip in storage; OS keyring test ignored or feature-gated when keychain unavailable. Coverage: crypto 100%; storage ≥80%.

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md` §4.1–4.2
- Phase / sprint: `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.2
- Tasks: TASK-003
- Changelog: Unreleased FEAT-003

## How to Operate / Debug

1. Confirm store backend (memory vs OS keyring).
2. Reproduce unlock with test PIN only in local tests.
3. Delete entry via `store.delete` to simulate wipe.
4. Never print `MasterKey` or `Identity` in logs.
