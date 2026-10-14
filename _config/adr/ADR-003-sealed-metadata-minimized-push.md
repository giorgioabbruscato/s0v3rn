## ADR-003: Sealed / metadata-minimized push notifications

**Date:** 2026-10-14  
**Status:** Accepted  
**Deciders:** SovereignChat maintainers  

Status values: Proposed | Accepted | Rejected | Deprecated

### Context

Wave A requires mobile push (and desktop notifications) for a usable messenger (FEAT-072). Common messenger designs put sender name and message preview in FCM/APNs payloads, which exposes content and social metadata to platform providers and contradicts SovereignChat’s E2EE / no-PII / dumb-node principles. Related: FEAT-017/038 fetch paths, FEAT-075 mute, FEAT-010 antispam.

### Decision

1. **Wake-only (or equivalent sealed) push:** Network push payloads MUST NOT contain plaintext message bodies, subject lines, or server-asserted display names. Preferred pattern: opaque wake / “new activity” signal that causes the client to authenticate, fetch ciphertext, decrypt locally, then render a **local** notification.
2. **Optional sealed blob:** If a platform requires a non-empty payload, the only allowed extra is an opaque ciphertext blob decryptable solely on device (no provider-visible preview). Prefer wake-only when platform constraints allow.
3. **Desktop:** OS notifications follow the same content rules (local decrypt before body text).
4. **Mute/block:** Honored client-side before showing notifications (FEAT-075).
5. **Logging:** Push tokens and payloads never written to logs in full; no PII.

### Consequences

| Positive | Negative | Neutral |
|----------|----------|---------|
| Preserves E2EE and reduces provider metadata | Users may see generic “New message” until fetch completes | Aligns with Signal-like sealed sender / sparse push patterns |
| Dumb node does not learn notification copy | Slightly slower perceived notify vs plaintext preview | Requires careful battery/fetch coalescing |
| Clear testable allowlist for payloads | Platform push setup still needs operator secrets out-of-band | Does not solve network-level traffic analysis alone |

### Alternatives Considered

| Option | Pros | Cons | Why Rejected |
|--------|------|------|--------------|
| Plaintext preview in FCM/APNs | Familiar UX | Breaks confidentiality vs providers | Rejected |
| No push; poll only | Max privacy | Poor mass-market UX | Rejected for Wave A product bar |
| Server-rendered “encrypted” strings without real seal | Looks private | Security theater; still metadata-rich | Rejected |

### References

- `_config/architecture-decisions.md`
- `_config/security.md`
- Registration auth: TASK-106 (device-signed `POST/DELETE /api/v1/devices/push`); wake payload rules unchanged
- FEAT-072, TASK-072, FEAT-075
- Post-M6 Feature Waves plan (Wave A)
