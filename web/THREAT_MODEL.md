# Emergency web threat model deltas (FEAT-058)

Compared to **mobile** (Keychain/Keystore) and **desktop** (OS keychain / Tauri):

| Aspect | Mobile / Desktop | Emergency web |
|--------|------------------|---------------|
| Persistence | OS secure storage | `sessionStorage` sealed blob only (tab-scoped) |
| Process isolation | App sandbox + OS | Shared browser process / extensions |
| Screenshot / UI | OS protections (partial) | Weak — user must avoid sharing |
| Recommended role | Primary | **Emergency only** |
| Crypto location | Rust FFI / Tauri Rust | Rust **WASM** (same algorithms; weaker host) |

## Mandatory UX

Security gate must be accepted each browser session before identity or chat controls appear.

## Allowed smoke

Local `sovereign-node` only (`VITE_SOVEREIGN_NODE_URL` / default `http://127.0.0.1:8443`). Ciphertext REST path — no plaintext logs.

## Explicit non-goals

- App Store / Play packaging  
- Production cloud hosting of this client as default  
- Claiming parity with mobile Secure Enclave / Keystore
