# FEAT-058: React + WASM emergency web client

**ID:** FEAT-058  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Phase 5 emergency web client for limited-trust access when native apps are unavailable—with mandatory warnings and Rust/WASM crypto only.

## Behavior

Happy path: user acknowledges security gate; WASM seal/unseal works; ciphertext chat smoke against local node succeeds; threat model deltas documented.

## Architecture

- UI: `web/` React (Vite)
- Crypto: `crates/sovereign-wasm` → `sovereign-crypto`
- Build: `./scripts/build_wasm.sh` → `web/public/wasm/`

## Public APIs / UI Surfaces

- `SecurityGate` mandatory ack
- WASM: `identityGenerateSeal` / `identityUnseal`
- `./scripts/web_smoke.sh`

## Security and Privacy

Mandatory warnings; no JS crypto for identity; no PII logs; local node only for smoke.

## Configuration, Limits, and TTLs

`VITE_SOVEREIGN_NODE_URL` / `SOVEREIGN_NODE_URL`

## Testing

- `npm test` (gate)
- `cargo test -p sovereign-wasm`
- `./scripts/web_smoke.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-058
- Threat deltas: `web/THREAT_MODEL.md`
- Evidence: `stages/03_verify/output/verify-notes-feat-058.md`

## How to Operate / Debug

1. `./scripts/web_smoke.sh`
2. `cd web && npm run dev` for UI (after wasm build)
3. Never default to production cloud
