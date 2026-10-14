# FEAT-005: Shamir guardian recovery shares

**ID:** FEAT-005  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Tier-2 recovery needs splitting master entropy among guardians so no single guardian can steal the identity, while K-of-N can restore it.

## Behavior

Split master entropy into N=5 shares with threshold K=3. Fewer than 3 shares fail reconstruction; 3+ succeed and restore the same `public_id`. Each share can be sealed to a guardian X25519 public key; without the guardian private key the sealed share is useless. A local `RecoveryVault` accepts opened shares and expires after 24h TTL (clears shares).

## Architecture

`sovereign-crypto` only (`shamir` via **blahaj** GF(256) dealer — TASK-107 / RUSTSEC-2024-0398 fix replacing `sharks` 0.5.0; guardian seal; vault). Network delivery of shares is out of scope.

## Public APIs / UI Surfaces

```rust
let shares = identity.split_shares(5, 3)?;
assert!(Identity::combine_shares(&shares[..2]).is_err());
let restored = Identity::combine_shares(&shares[..3])?;
let sealed = seal_share_for_guardian(&shares[0], guardian_x25519_pk)?;
let opened = open_share(&sealed, &guardian_x25519_sk)?;
```

## Security and Privacy

Shares are secret key material. Sealed shares use ephemeral ECDH + AEAD. Vault must not log share bytes. Errors omit secrets.

## Configuration, Limits, and TTLs

Default N=5, K=3. Recovery vault TTL default 24 hours.

## Testing

2-share fail / 3-share success; sealed share opens only with correct secret; expired vault rejects recover. Crypto coverage 100%.

## Related Documents

- ADRs: `_config/architecture-decisions.md` §4.2; ADR-001
- Phase / sprint: `_config/sprints/07_SPRINT_1_TASKS.md` Task 1.4; `_config/phases/01_PHASE_1_IDENTITY_TRUST.md`
- Tasks: TASK-005
- Changelog: Unreleased FEAT-005

## How to Operate / Debug

Use test identities only. If combine fails, verify share set completeness and vault expiry.
