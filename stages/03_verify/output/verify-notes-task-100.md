# Verify notes — TASK-100 Argon2id PIN KDF

**Date:** 2026-10-15

## Decision

Raise to **v2** (32 MiB / t=3 / p=1) for new seals; keep v1 open. See `_config/crypto/argon2id-pin-kdf.md`.

## Automated

```bash
./scripts/check_argon2id_params.sh
cargo test -p sovereign-crypto --lib v2_derive_under_two_seconds_on_host -- --nocapture
cargo test -p sovereign-crypto --lib
```

Host (this run, debug): v2 derive finished in **~0.54 s** (guard &lt; 2 s).

## Device lab (human / soft gap)

1. Create identity on mid-range Android / iPhone (new seal = v2).
2. Time unlock PIN path; expect typically under ~1 s perceived.
3. Confirm a previously sealed v1 blob (if available) still unlocks.
4. Confirm wrong PIN still fails closed (AEAD) with lockout delays (TASK-088).

## Lockout interaction

TASK-088 progressive lockout remains **required** — KDF cost alone does not protect short PINs at interactive speed.
