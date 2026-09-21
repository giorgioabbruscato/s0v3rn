## ADR-001: Identity seal in crypto, persistence in storage

**Date:** 2026-09-21  
**Status:** Accepted  
**Deciders:** SovereignChat maintainers  

Status values: Proposed | Accepted | Rejected | Deprecated

### Context

Sprint 1 requires encrypting identity material with a master key and persisting it in OS keychain/keystore so keys survive restart and stay unavailable without PIN/biometric unlock. `sovereign-crypto` must remain a leaf (no UI/server/keyring). Historical ADRs place reusable storage traits in `sovereign-storage` and require hierarchical HKDF key derivation.

Related: FEAT-003, TASK-003; `_config/architecture-decisions.md` §1 crate layout, §4.1 hierarchical keys, §4.2 cryptographic identity.

### Decision

1. **`sovereign-crypto`** owns master entropy, HKDF child seeds, AEAD seal/unseal of identity material, BIP-39, and Shamir share split/combine (plus guardian share AEAD). It exposes `SealedIdentity`, `MasterKey`, and recovery APIs only.
2. **`sovereign-storage`** owns the `IdentityKeyStore` trait and backends that persist opaque `SealedIdentity` bytes (in-memory for tests; desktop OS keychain via `keyring`). Mobile Keychain/Keystore backends arrive later via FFI implementing the same trait—not inside `sovereign-crypto`.
3. PIN/biometric **unlock** means: derive or release `MasterKey` only after local unlock; wrong unlock fails AEAD open. OS session unlock may gate keychain read; crypto never calls Flutter/Tauri APIs.

### Consequences

| Positive | Negative | Neutral |
|----------|----------|---------|
| Preserves crypto leaf crate | Mobile keychain not in this ADR’s first impl | Trait-first matches modular monolith |
| Clear seal vs persist boundary | Desktop keyring behavior varies by OS | FFI backends can match the trait later |

### Alternatives Considered

| Option | Pros | Cons | Why Rejected |
|--------|------|------|--------------|
| Put `keyring` inside `sovereign-crypto` | Fewer crates | Violates leaf/crypto purity | Rejected |
| File-only encrypted store | Simple | Contradicts “keys in OS keychain” | Rejected as sole backend |
| Defer all persistence | Faster | Blocks Sprint 1.2 acceptance | Rejected |

### References

- `_config/architecture-decisions.md`
- `_config/architecture.md`
- `_config/security.md`
- `_config/sprints/07_SPRINT_1_TASKS.md`
