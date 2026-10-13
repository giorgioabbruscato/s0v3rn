# FEAT-014: Fixed-size 3-layer onion packet construction

**ID:** FEAT-014  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Anonymous routing requires 3-hop onion packets of fixed size so traffic analysis cannot distinguish message lengths. Sprint 3 Task 3.1 needs build/peel APIs using X25519 shared secrets.

## Behavior

Happy path: given three hop X25519 public keys and a payload, `OnionPacket::build` produces a **4096-byte** packet. Each hop can `peel` only its layer with the hop’s X25519 secret, revealing the next header + remaining blob. After three peels, the payload is recovered (with padding stripped).

## Architecture

New crate `sovereign-network` depending on `sovereign-crypto` (+ `sovereign-protocol` allowed). Module `onion`. AEAD via crypto patterns (AES-GCM) with HKDF from X25519 shared secret.

## Public APIs / UI Surfaces

```rust
let pkt = OnionPacket::build(&[hop1_pk, hop2_pk, hop3_pk], payload)?;
assert_eq!(pkt.as_bytes().len(), 4096);
```

## Security and Privacy

- Fixed size thwarts length fingerprinting.
- Each hop learns only next address bytes in header (opaque node id placeholder).
- No PII in headers.

## Configuration, Limits, and TTLs

`ONION_PACKET_SIZE = 4096`. Exactly 3 hops for v1.

## Testing

Unit tests: size, peel each hop, wrong key fails, payload round-trip. Coverage ≥80% for network crate.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1)
- Sprint: `_config/sprints/09_SPRINT_3_TASKS.md` Task 3.1
- Tasks: TASK-014
- Changelog: FEAT-014

## How to Operate / Debug

`cargo test -p sovereign-network onion`
