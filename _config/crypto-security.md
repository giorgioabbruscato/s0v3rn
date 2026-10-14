# Crypto security considerations (Sprint 1)

Stable Layer 3 reference for `sovereign-crypto` / `sovereign-storage` identity work (FEAT-002–FEAT-007). Complements `_config/security.md` with Sprint 1 specifics.

## Assets

| Asset | Sensitivity | Handling |
|-------|-------------|----------|
| Master entropy (16/32 bytes) | Critical | CSPRNG; zeroize; never log |
| Ed25519 / X25519 private keys | Critical | Derived via HKDF; zeroize; never leave Rust except sealed |
| BIP-39 mnemonic | Critical (equivalent to master) | Offline display only; never log or network |
| Shamir shares | High (threshold-dependent) | Seal to guardian X25519; vault TTL |
| PIN / `MasterKey` | High | Argon2id derive; never log |
| `SealedIdentity` blob | Medium-High | OS keychain/keystore; still sensitive |
| `public_id` (`Sov_…`) | Public | Safe to log |

## Required properties

1. **CSPRNG only** for master entropy, nonces, PIN salts, Shamir dealer RNG (`getrandom` / `OsRng`).
2. **Typed errors** (`CryptoError`, `StorageError`) with fixed English messages—no secret substrings.
3. **Debug redaction** for `Identity`, `RecoveryShare`, sealed types (`[redacted]`).
4. **AEAD at rest**: AES-256-GCM seal of master entropy under PIN-derived `MasterKey` (ADR-001).
5. **Threshold recovery**: Shamir N=5, K=3; under-threshold combine fails.
6. **Vault TTL**: default 24h (`DEFAULT_VAULT_TTL`); expired vault clears and rejects deposits.
7. **Crypto in Rust only**: Flutter/Dart must call FFI; forbidden Dart crypto crates are enforced by `scripts/validate_architecture.py`.

## Defaults (v1)

| Parameter | Value |
|-----------|-------|
| Public ID | `Sov_` + Base58Check(Ed25519 verifying key), length 45–55 |
| Mnemonic | BIP-39 12 or 24 words from master entropy |
| PIN KDF | Argon2id versioned params (TASK-100): **v2** new seals = 32 MiB / t=3 / p=1; **v1** legacy open = 19 MiB / t=2 / p=1 — see [`crypto/argon2id-pin-kdf.md`](crypto/argon2id-pin-kdf.md) |
| Seal | AES-256-GCM, CSPRNG nonce |
| Shamir | N=5, K=3 via `blahaj` (unbiased coeffs; not `sharks` 0.5.0 / RUSTSEC-2024-0398) |
| Recovery vault | 24h TTL |
| TLS (node) | `rustls` ≥ 0.23.46 (TASK-107) |

## What must never be logged or telemetried

- PIN, mnemonic words, master entropy, raw share bytes, `MasterKey`, signing/X25519 secrets
- Unsealed identity internals
- Error payloads that echo user-supplied secrets

Safe: `public_id`, sealed blob *length*, error enum variant names, timing metrics without secret inputs.

## Threat notes (Sprint 1 scope)

| Threat | Mitigation in-tree | Residual |
|--------|--------------------|----------|
| Disk theft of sealed blob | PIN/AEAD; OS keychain; UI progressive lockout (TASK-088: 1–300s backoff, 10 fails → 15m); Argon2id v2 cost (TASK-100) | Short-PIN offline still feasible with huge compute; prefer longer PIN/passphrase; Auto-Wipe after N **not shipped** (Phase 5 ⬜ product-gated) |
| Lost device | Mnemonic + Shamir guardians | Social engineering of guardians |
| Malicious guardian | Needs K=3; shares AEAD-sealed to guardian | Collusion of ≥3 guardians |
| Log scraping | Redacted Debug; fixed errors | Misconfigured app logging outside crates |
| Side channels | Constant-time AEAD tags via library | Formal timing analysis → external audit |

## Audit boundary

Automated harness covers unit/integration tests, secret non-leakage asserts (FEAT-006), architecture/docs gates, and coverage thresholds. Formal cryptographic / side-channel audit is **out of band** (roadmap Month 4).

## Related

- ADR-001, FEAT-002–FEAT-007
- `_config/security.md`, `_config/ffi-flutter-identity.md`
- `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.6
