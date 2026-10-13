# SovereignChat emergency web (FEAT-058)

React + Rust/WASM client for **emergency** use only.

## Build WASM

```bash
./scripts/build_wasm.sh   # needs wasm32 target + wasm-bindgen-cli
```

## Dev / test

```bash
cd web
npm install
npm test
npm run build
```

## Smoke vs local node

```bash
./scripts/web_smoke.sh
# or: cd web && VITE_SOVEREIGN_NODE_URL=http://127.0.0.1:18443 npm run smoke
```

## Security

- Mandatory warning gate (`SecurityGate`)
- Crypto only via `public/wasm` (sovereign-wasm)
- Threat deltas: `THREAT_MODEL.md`
- No PII in console logs by design
