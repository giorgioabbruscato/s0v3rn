# FEAT-073: Delivery status and offline send queue UX

**ID:** FEAT-073  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Swarm ACK and server `delivered` plumbing exist, but the chat UI does not show send state or retry. Users need sent / relayed / delivered ticks and an offline queue so unreliable networks do not feel broken — without read receipts or typing indicators.

## Behavior

Happy path: outgoing message shows progression `pending → sent → delivered` (wording/ticks TBD in UI) based on local send success and ACK/delivered signals; on offline compose, message enters outbox and auto-retries when connectivity returns; user can manually retry or delete failed outbox items.

Edge cases:

- Permanent reject (PoW/rate limit) → `failed` state with safe reason; retry after backoff.
- ACK never arrives → remain `sent` (not delivered); do not invent read state.
- App kill mid-queue → persist outbox in sealed local store; resume on unlock.
- Group sends: per-message delivery aggregate rules documented (e.g. delivered when swarm ACK for own send path succeeds) — no per-member read receipts.

## Architecture

- Flutter: composer/outbox controllers in `mobile/lib/chat/`
- Network: FEAT-017 ACK, FEAT-038 store/retrieve, FEAT-012 PoW send
- Persistence: sealed local outbox queue

Data flow: compose → enqueue → seal/send → mark sent → observe ACK/delivered → update tick; on failure → failed + retry.

Dependencies: FEAT-017, FEAT-038, FEAT-070.

## Public APIs / UI Surfaces

- Message row status icons/labels: `pending | sent | delivered | failed`
- Outbox / failed retry UI
- Errors: `QUEUE_FULL`, `SEND_REJECTED`, `OFFLINE`

## Security and Privacy

- Status is local UX over existing ACK metadata — not read receipts
- Do not log plaintext outbox bodies
- No typing indicators in this FEAT

## Configuration, Limits, and TTLs

- Max outbox size and retry backoff defaults in TASK
- Align with message TTL so expired ciphertext is not retried forever

## Testing

- Widget/unit: state machine transitions
- Integration: kill network mid-send → resume → delivered
- Tests assert no read-receipt API is introduced

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A; `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- Tasks: TASK-073
- Changelog: Unreleased FEAT-073

## How to Operate / Debug

1. Airplane mode → send → see pending/outbox → go online → sent/delivered.
2. Inspect local outbox count in debug screen (no plaintext).
3. If stuck `sent`, check swarm ACK path on node; do not assume read.
