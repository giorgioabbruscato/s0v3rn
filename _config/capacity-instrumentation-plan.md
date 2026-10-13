# Capacity + instrumentation plan (~1,000 beta users)

**FEAT-052 / M6 readiness** — planning artifact only. Does **not** require load-testing to 1,000 real users or acquiring them.

## Targets (planning assumptions)

| Signal | M6 planning target | Notes |
|--------|-------------------|--------|
| Concurrent online devices | ~200–400 | Not all of 1,000 online at once |
| Registered beta identities (client-side) | ~1,000 | Roadmap success line; ops/marketing Out of this FEAT |
| Messages/day (ciphertext) | ~50k | Rough envelope for disk + TTL churn |
| Federated peer fan-out | ≤8 peers configured | Per-node `SOVEREIGN_FEDERATION_PEERS` |
| Large-tier IPFS objects | Local Kubo or operator peer | FEAT-049; pin TTL documented |

## Metrics (no PII)

Expose / plan for (names illustrative; implement in Sprint 8+ as needed):

- `sc_messages_stored_total` / purged_total  
- `sc_active_connections`  
- `sc_bandwidth_bytes_total`  
- `sc_uptime_seconds`  
- Federation: handshake success/fail counts (**not** peer sovereign IDs)  
- gRPC TLS handshake failures (status only)  
- IPFS put/get error rates  

**Never** label metrics with usernames, phone numbers, or message content.

## Logging redaction

- Default `RUST_LOG=info` — no ciphertext bodies, no PIN/mnemonic.
- Debug federation logs: URL + byte length only (FEAT-050).

## Scale triggers

| Condition | Action |
|-----------|--------|
| Disk growth > plan (TTL not keeping up) | Lower default TTLs; add storage; audit orphaned IPFS pins |
| p95 REST/gRPC latency > budget under load | Sprint 8 Task 8.1 load harness; tune swarm assignment |
| Federation peer error rate spike | Quarantine peer; check TLS mismatch; no cleartext fallback |
| Mobile crash / Keystore `BACKEND` rate high | File issues; simulator vs device matrix (FEAT-051 soft gaps) |

## Validation approach (not Done criteria for 052)

1. Local compose smokes (TLS, federation, IPFS) — documented in M6 pack.  
2. Sprint 8 FEAT-053 network load harness for p50/p95 under multi-peer load — **Done** (`stages/03_verify/output/network-load-baseline.md`).  
3. Human ops for acquisition toward 1,000 users — **Out** of engineering Done.

## Related

- `_config/deployment.md` monitoring section  
- `_config/m6-launch-readiness-pack.md`  
- Roadmap Sprint 8 Task 8.1 → FEAT-053 when promoted  
