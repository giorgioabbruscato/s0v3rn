# Privacy nutrition labels (no-PII design)

Aligned with SovereignChat architecture: no accounts with email/phone; E2EE; local-first.

## App Store (approximate mapping)

| Category | Answer | Notes |
|----------|--------|--------|
| Contact Info | Not collected | No email/phone account |
| Health & Fitness | Not collected | — |
| Financial | Not collected | — |
| Location | Not collected | — |
| Sensitive Info | Not collected | — |
| Contacts | Not collected | — |
| User Content | Data linked to identity **on device only** | Sealed messages stay local / E2EE; operators do not read plaintext |
| Identifiers | Device ID for multi-device sync (opaque) | Not advertising ID; see FEAT-059 |
| Usage Data | Optional diagnostics **without PII** | Beta cohort reports use aggregates only |
| Diagnostics | Crash logs if enabled — strip PII | Prefer local-only |

## Play Data safety (approximate mapping)

| Data type | Collected? | Shared? | Encrypted in transit? |
|-----------|------------|---------|------------------------|
| Personal info | No | — | — |
| Financial | No | — | — |
| Messages | App handles sealed ciphertext; store is E2EE | Not shared with developer plaintext | TLS to self-host node + E2EE payload |
| App activity | Optional aggregate | No | TLS if sent |
| Device IDs | Opaque device ids for sync | No ads | — |

**Operator rule:** never claim “no data collected” if a hosted beta node stores sealed ciphertext metadata — describe accurately as sealed/ciphertext + no PII account data.
