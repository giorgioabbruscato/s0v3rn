# Argon2id PIN KDF parameters (TASK-100 / M-15)

**MASVS:** MASVS-CRYPTO-2  
**Crate:** `sovereign-crypto` (`MasterKey`, `PinKdfParams`)

## Threat model

| Attacker | Capability | Primary control |
|----------|------------|-----------------|
| Interactive unlock on-device | Guess PIN in UI | **TASK-088** progressive lockout (required) |
| Offline stolen sealed blob | GPU/CPU hash PIN candidates | Argon2id cost × PIN entropy |
| Coercion / shoulder-surf | Short PIN | UX: prefer ≥6 digits / passphrase (product guidance) |

Raising KDF alone is **insufficient** for 4-digit PINs without lockout. Lockout remains mandatory.

## Decision (raise + version)

| Version | Seal byte | Memory | Iterations | Parallelism | Use |
|---------|-----------|--------|------------|-------------|-----|
| **v1** (legacy) | `1` | 19 MiB (`19*1024` KiB) | 2 | 1 | Open existing blobs only |
| **v2** (current) | `2` | 32 MiB (`32*1024` KiB) | 3 | 1 | **New** `seal_with_pin` |

Rationale: ~2–3× offline cost vs RFC 9106 “second option” (v1), still interactive on mid-range phones; avoids 64 MiB first-option memory pressure on low-end devices. Algorithm remains Argon2id v0x13; output 32 bytes.

**Not chosen:** keep-only accept-risk (params stay modest for offline). **Not chosen:** jump to 64 MiB/t=3 without device-lab confirmation.

## Migration

- Layout unchanged: `version || salt(16) || nonce(12) || ciphertext`.
- `SealedIdentity::from_bytes` accepts `1` and `2`.
- `Identity::unseal_with_pin` selects params via `PinKdfParams::for_seal_version`.
- Existing v1 Keystore blobs continue to unlock; new creates write v2.
- Optional re-seal-on-unlock to upgrade v1→v2 is **deferred** (not required for Done).

## Benchmarks

| Environment | Target | Evidence |
|-------------|--------|----------|
| CI / host | v2 derive **&lt; 2 s** | `master::tests::v2_derive_under_two_seconds_on_host` |
| Device lab (human soft gap) | Unlock feels &lt; ~1 s typical mid-range | `stages/03_verify/output/verify-notes-task-100.md` |

Measure:

```bash
cargo test -p sovereign-crypto --lib v2_derive_under_two_seconds_on_host
./scripts/check_argon2id_params.sh
```

## Residual

Short PINs remain guessable offline given unlimited compute; users should use longer PINs/passphrases. Auto-wipe after N fails is **not shipped** (Phase 5 ⬜ product-gated; progressive lockout via TASK-088).
