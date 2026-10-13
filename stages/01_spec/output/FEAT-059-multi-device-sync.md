# FEAT-059: Multi-device sync

**ID:** FEAT-059  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Phase 5.4 multi-device sync: QR link + ECDH pairing, conflict rules, link/revoke UI, &lt;30s sync target.

## Behavior

Happy path: pair second device via QR/ECDH; sync merge completes within acceptance window; revoke works.

## Architecture

- Core: `sovereign-crypto::device_sync` (QR `sovdev1:` / response `sovdevr1:`, X25519 ECDH → HKDF channel key, AEAD seal, `DeviceRegistry`, `merge_sync`)
- WASM: `sovereign-wasm` pairing + list/revoke exports for emergency web
- UI: mobile Devices tab, web `DevicesPanel`, desktop index pointer
- Smoke: `scripts/device_sync_smoke.sh`

## Conflict policy

Higher `version` wins; equal version → lexicographically greater `device_id`. Revoked devices cannot re-link the same id. Pairing TTL default 5 minutes.

## Public APIs / UI Surfaces

Pairing QR, device list, revoke controls (mobile / web / desktop docs).

## Security and Privacy

ECDH channel; no PII in sync logs; sealed blobs only; channel keys zeroized on drop.

## Configuration, Limits, and TTLs

- `DEFAULT_PAIRING_TTL` = 300s  
- `SYNC_ACCEPTANCE_WINDOW` = 30s  

## Testing

- Unit: ECDH round-trip, registry, conflict rules, sync &lt;30s (`device_sync` tests)
- Smoke: `./scripts/device_sync_smoke.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-059
- Roadmap Task 9.3

## How to Operate / Debug

1. `./scripts/device_sync_smoke.sh`
2. Web: Devices panel after security gate (rebuild WASM via `./scripts/build_wasm.sh`)
3. Mobile: Devices tab — list/link/revoke UI; crypto authority remains Rust
