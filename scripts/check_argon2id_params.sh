#!/usr/bin/env bash
# TASK-100 — assert versioned Argon2id PIN KDF params.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail() { echo "ERROR: $*" >&2; exit 1; }

MASTER="$ROOT/crates/sovereign-crypto/src/master.rs"
SEAL="$ROOT/crates/sovereign-crypto/src/seal.rs"
CRYPTO="$ROOT/_config/crypto-security.md"
POLICY="$ROOT/_config/crypto/argon2id-pin-kdf.md"

[[ -f "$MASTER" ]] || fail "missing master.rs"
[[ -f "$POLICY" ]] || fail "missing argon2id-pin-kdf.md"

grep -q 'PIN_KDF_V1' "$MASTER" || fail "must define PIN_KDF_V1"
grep -q 'PIN_KDF_V2' "$MASTER" || fail "must define PIN_KDF_V2"
grep -q 'PIN_KDF_CURRENT' "$MASTER" || fail "must define PIN_KDF_CURRENT"
grep -q 'memory_kib: 32 \* 1024' "$MASTER" || fail "v2 must use 32 MiB"
grep -q 'iterations: 3' "$MASTER" || fail "v2 must use t=3"
grep -q 'derive_from_pin_with_params' "$MASTER" || fail "must expose versioned derive"
grep -q 'for_seal_version' "$MASTER" || fail "must map seal version → params"
grep -q 'SEAL_VERSION_CURRENT' "$SEAL" || fail "seal must track current version"
grep -q 'version != 1 && version != 2' "$SEAL" || fail "from_bytes must accept v1 and v2"
grep -q 'PinKdfParams::for_seal_version' \
  "$ROOT/crates/sovereign-crypto/src/identity.rs" \
  || fail "unseal_with_pin must use seal version"
grep -q 'TASK-100\|PIN_KDF_V2\|32 MiB' "$CRYPTO" || fail "crypto-security must document TASK-100"
grep -q 'TASK-088' "$POLICY" || fail "policy must reference lockout"

echo "OK: TASK-100 Argon2id PIN KDF versioning present"
echo "NOTE: device-lab timing on phones remains human soft gap (host CI <2s guard)."
