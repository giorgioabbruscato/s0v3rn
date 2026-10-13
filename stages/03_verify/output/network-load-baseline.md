# Network load baseline (FEAT-053)

**Scope:** local in-process harness only (no cloud).  
**Peers:** 10 · **Hops:** 3

## Sustained 3-hop onion load

| Metric | Value |
|--------|-------|
| Samples (ok) | 200 |
| Failures | 0 |
| p50 | 5.784833ms |
| p95 | 6.455166ms |
| max | 9.375833ms |

## Swarm failure / reassignment

| Metric | Value |
|--------|-------|
| Failed nodes | 3 |
| Epoch before → after | 1 → 2 |
| Membership changed | true |
| Onion ok after | true |
| Recovery latency | 6.179416ms |

## Notes

- Traffic is opaque ciphertext-sized bytes; report contains no sovereign IDs or plaintext.
- Extends FEAT-018 ten-node testnet with percentiles + scripted reassignment.
