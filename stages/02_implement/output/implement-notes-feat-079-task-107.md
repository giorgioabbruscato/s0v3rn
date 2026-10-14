# Implement notes — TASK-107 (sharks/rustls)

## Changes

- Workspace: `sharks` → `blahaj` 0.6; `Cargo.lock` removes `sharks` 0.5.0
- `crates/sovereign-crypto/src/shamir.rs` uses `blahaj::{Sharks, Share}`
- Locked `rustls` **0.23.46**

## Verify

```bash
cargo test -p sovereign-crypto --lib shamir
cargo audit   # no RUSTSEC-2024-0398; no vulns (warnings only)
rg 'name = "sharks"' Cargo.lock   # expect empty
```

## Advisory triage

| ID | Status |
|----|--------|
| RUSTSEC-2024-0398 | Cleared (no `sharks`) |
| rustls &lt; 0.23.46 / 2026-0346–0349 | Cleared / not present after bump |
| Unmaintained/unsound warnings | Deferred to TASK-108 / desktop deps |
