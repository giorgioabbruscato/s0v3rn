# FEAT-070: Conversation UI (list, thread, composer)

**ID:** FEAT-070  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-051 shipped a ciphertext chat smoke tab, not a daily messenger. European mass-market users and company self-hosters need a real conversation list, thread history, and composer for 1:1 and groups so SovereignChat is usable without weakening E2EE or the dumb-node model.

## Behavior

Happy path: after unlock, the user sees a conversation list (1:1 and groups they belong to); opens a thread with decrypted history from local store; composes and sends a text message via existing X3DH/ratchet (1:1) or group keys; receives and renders new messages; navigates back to the list with unread indicators that do not require read receipts.

Edge cases and failure behavior:

- Node unreachable → show offline state; queue send if FEAT-073 present, else fail with safe error and retry affordance.
- Missing session / hard ratchet fail → typed session error; prompt resync path (FEAT-025); never show plaintext from failed open.
- Empty list → clear empty state with invite CTA (FEAT-071).
- Group epoch rotation mid-thread → decrypt with current epoch; show membership change system line without PII beyond crypto IDs / local labels.

## Architecture

- Flutter UI: `mobile/lib/chat/` replaces smoke-only surface; list + thread + composer widgets
- Crypto: existing FFI → `sovereign-crypto` seal/open (no Dart cryptography)
- Protocol: FEAT-021–030 (X3DH, ratchet, groups); REST messages FEAT-038; swarm poll/ACK FEAT-017
- Local history: client encrypted store (ADR-001 / SQLCipher client path when available); server holds ciphertext only

Data flow: unlock → load conversation index locally → open thread → decrypt envelopes → compose → seal → PoW/send → persist ciphertext + local plaintext under device seal.

Dependencies: FEAT-051 (shell), FEAT-024/030 (message crypto), FEAT-038; ADR-001.

## Public APIs / UI Surfaces

- Screens: `ConversationListScreen`, `ThreadScreen`, `Composer`
- Replace or subsume `ChatSmoke` tab in `HomeShell`
- Errors: `OFFLINE`, `SESSION_MISSING`, `AEAD_FAILED`, `SEND_REJECTED` — safe user-facing strings only

## Security and Privacy

- Plaintext only in memory / device-sealed local DB; never log message bodies, PINs, or keys
- No read receipts or typing indicators in this FEAT (Wave A lock)
- Server remains dumb: opaque ciphertext, no social-graph analytics

## Configuration, Limits, and TTLs

- Respect server message TTL / `expires_at` (FEAT-038)
- Local history retention: device-local until user clears or TTL purge; document default

## Testing

- `cd mobile && flutter test` for list/thread/composer widgets (fixtures, no live keys in CI)
- Integration: two local identities send/receive against `sovereign-node`
- Evidence path: `stages/03_verify/output/verify-notes-feat-070.md` when implemented

## Related Documents

- ADRs: ADR-001; `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A (plan); `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- Tasks: TASK-070
- Changelog: Unreleased item referencing FEAT-070

## How to Operate / Debug

1. Unlock app → Conversations tab → open thread → send text against documented node URL.
2. If decrypt fails, check session/resync; do not dump ciphertext to logs.
3. Roll back UI behind feature flag or revert tab to smoke only if release regresses.
