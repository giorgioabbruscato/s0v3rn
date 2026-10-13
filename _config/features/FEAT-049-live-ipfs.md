# FEAT-049: Live IPFS peer integration

**ID:** FEAT-049  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-033 shipped an IPFS stub for Large-tier file CID put/get/delete/TTL. Production networking needs a configurable live Kubo/HTTP API peer so Large-tier upload/fetch is proven against a real daemon (local or compose), closing the live-IPFS soft gap for M6.

## Behavior

Happy path: configuration selects a live IPFS HTTP API endpoint; Large-tier content is uploaded and fetched via that peer; integration test runs against a local Kubo daemon or documented compose service; stub remains available for unit tests without a daemon.

Edge cases:

- Daemon unreachable → clear error/timeout; no PII in logs; do not hang forever.
- TTL/delete behavior matches existing file TTL policy against live peer capabilities (document any gaps).
- Misconfigured URL → fail fast at startup or first use per documented policy.

## Architecture

`crates/sovereign-storage` IPFS client (replace/extend stub path from FEAT-033); server/file path wires configurable backend. Crypto file cipher remains in `sovereign-crypto` (E2EE before upload). No Dart crypto.

## Public APIs / UI Surfaces

- Config: IPFS API base URL / enable-live flag (TOML + `SOVEREIGN_*` env)
- Storage trait methods: put/get/delete (CID) against live peer
- Errors: timeout, unreachable, unexpected API status

## Security and Privacy

- Upload ciphertext only (E2EE); never log plaintext file bytes.
- No PII in IPFS client logs.
- Prefer private/local daemon in tests; document threat notes for public gateways.

## Configuration, Limits, and TTLs

- Existing file tiers and TTL (e.g. 24h) remain; document live-peer TTL/pin behavior.
- Defaults: stub for unit tests; live URL for integration/compose.

## Testing

- Integration test: Large-tier upload/fetch against local daemon or compose service
- Unit tests keep using stub
- Document how to run the live test in CI or verify-notes

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.6
- Tasks: TASK-049
- Related: FEAT-033, FEAT-035
- Changelog: Unreleased item referencing FEAT-049 (on implementation)

## How to Operate / Debug

1. Start Kubo/compose IPFS; set API URL; run integration test.
2. On failure, check API port, API auth (if any), and pin/TTL settings.
3. Fall back to stub only for offline unit tests—not production Large-tier.
