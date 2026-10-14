# FEAT-072: Privacy-preserving push and desktop notifications

**ID:** FEAT-072  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Daily messengers need wake-ups when a message arrives. Naive FCM/APNs payloads expose content and metadata. This FEAT adds mobile push and desktop notifications that wake the client without putting plaintext (or rich social metadata) in provider payloads, per ADR-003.

## Behavior

Happy path: user grants notification permission; client registers a push endpoint with their home node using an opaque device push token; on inbound ciphertext, node sends a minimal wake signal; client fetches/decrypts and shows a local notification (“New message” or local contact label only — never server-supplied body).

Desktop (paired with FEAT-076): local/OS notifications when app is backgrounded, same content rules.

Edge cases:

- Permission denied → in-app banner explaining polling-only mode; app remains usable.
- Provider token rotate/fail → re-register; typed error; no crash loops with PII.
- Mute (FEAT-075) → suppress notification for that conversation.
- Invalid/unauthenticated push → ignore; do not decrypt with wrong context.

## Architecture

- Clients: Flutter push plugin path; Tauri notification API on desktop
- Node: push dispatch table keyed by opaque device id + crypto identity — no message body in push
- Design constraints: **ADR-003** (sealed / metadata-minimized push)
- Fetch path reuses swarm/REST poll (FEAT-017/038)

Data flow: message stored as ciphertext → node emits wake push (opaque) → OS wakes app → client auth fetch → decrypt locally → local notification UI.

Dependencies: FEAT-017, FEAT-038, FEAT-070, FEAT-075 (mute); ADR-003.

## Public APIs / UI Surfaces

- Settings: notification permission + enable/disable
- Node routes: signed `POST/DELETE /api/v1/devices/push` (TASK-106); internal wake dispatch on message store
- Errors: `PUSH_REGISTER_FAILED`, `PUSH_OWNER_MISMATCH`, `401` unsigned, `429` rate, `507` capacity

## Security and Privacy

- **Never** put plaintext message body, sender display name from server, or group subject in FCM/APNs payload
- Minimize metadata: prefer collapsible “new activity” wakes; avoid per-sender stable push analytics
- Push tokens are device secrets; no PII logs
- See ADR-003 for rejected alternatives (plaintext preview push, etc.)

## Configuration, Limits, and TTLs

- Registration TTL / re-register interval documented in TASK
- Rate-limit push dispatch per identity to resist spam wakes (align FEAT-010)

## Testing

- Unit: payload builder asserts no body/PII fields
- Integration: register → store message → mock provider receives wake-only payload
- Manual: background app receives wake and shows local decrypt notification

## Related Documents

- ADRs: ADR-003
- Phase / sprint: Post-M6 Wave A
- Tasks: TASK-072
- Changelog: Unreleased FEAT-072

## How to Operate / Debug

1. Enable notifications; confirm register on node logs without token plaintext dump.
2. Send message from peer; confirm provider payload is wake-only; client shows local notice after fetch.
3. Disable push → confirm polling still works; mute suppresses notices.
