## ADR-004: DMA messaging interoperability readiness (challenger posture)

**Date:** 2026-10-14  
**Status:** Accepted  
**Deciders:** SovereignChat maintainers  

Status values: Proposed | Accepted | Rejected | Deprecated

### Context

EU Digital Markets Act (DMA) obligations push designated gatekeeper messengers toward basic interoperability with third-party clients. SovereignChat aims to be a European privacy alternative and may need to **consume** gatekeeper interop APIs as a challenger for basic 1:1 text when available. This must not become “invent universal cross-app federation,” must not weaken E2EE/no-PII/dumb-node invariants, and is **Wave B** (design now, build later). Related product grill: Post-M6 Feature Waves.

### Decision

1. **Posture:** SovereignChat prepares as a **DMA challenger client** for basic 1:1 text interoperability with gatekeepers when lawful APIs exist — not as a gatekeeper, and not as a general-purpose bridge that federates all networks in Wave A/B product scope.
2. **Isolation:** Interop connectors live behind a dedicated boundary (crate/module), translating foreign protocol sessions into SovereignChat’s local sealed storage model. Gatekeeper traffic MUST NOT force plaintext retention on `sovereign-node` or create a server-side social graph of non-Sovereign users beyond opaque routing needs documented in a future FEAT.
3. **Crypto honesty:** Where gatekeeper interop cannot provide SovereignChat-equivalent E2EE, the UI MUST label the threat-model delta (e.g. “interoperable chat — different encryption guarantees”) and never claim identical onion/swarm protections for foreign hops.
4. **No Wave A build:** No production interop connector in Wave A. This ADR authorizes design spikes and FEAT stubs only until a dedicated Wave B FEAT is promoted.
5. **Out of scope here:** Stories, calls over DMA, bots over DMA, universal Matrix-style bridges to arbitrary networks as a primary product, admin compliance archives of interop plaintext.

### Consequences

| Positive | Negative | Neutral |
|----------|----------|---------|
| Clear EU strategy without category sprawl | Gatekeeper API timelines/uncertain UX | Can draft FEATs later without re-litigating posture |
| Protects core threat model with mandatory labeling | Dual-stack complexity when build starts | Challenger legal process remains human-owned |
| Avoids fake “we federate WhatsApp” marketing | Users may expect seamless WhatsApp replacement too early | Does not replace SovereignChat federation (FEAT-043/050) |

### Alternatives Considered

| Option | Pros | Cons | Why Rejected |
|--------|------|------|--------------|
| Ignore DMA / no interop ever | Simpler stack | Misses European distribution wedge | Rejected as long-term posture |
| Build universal bridges now (Wave A) | Marketing story | Huge scope; threat-model muddle | Rejected |
| Become a gatekeeper-scale hosted service | Interop provider role | Conflicts with self-host / no-PII product | Rejected |

### References

- `_config/architecture-decisions.md`
- FEAT-043 / FEAT-050 (SovereignChat federation — distinct from DMA)
- Post-M6 Feature Waves plan (Wave B item 2)
- Future Wave B FEAT (TBD) implementing this ADR
