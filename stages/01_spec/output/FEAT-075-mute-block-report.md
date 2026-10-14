# FEAT-075: Mute, block, and in-app report

**ID:** FEAT-075  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

FEAT-010 provides spam-report difficulty boosts at the protocol layer, but there is no user-facing mute, block, or report. Mass-market safety requires conversation mute, blocking a peer locally (and enforcing send/receive policy), and an in-app report that ties into existing antispam without creating a PII moderation dossier.

## Behavior

Happy path: from a conversation or contact, user can Mute (suppress notifications), Block (hide/refuse new messages from that ID; no outbound sends), or Report (confirm → client submits spam report signal that increases PoW difficulty per FEAT-010). Muted chats still receive and decrypt unless also blocked, per documented policy (default: mute = notifications only).

Edge cases:

- Block then invite again → require explicit unblock.
- Report without block → optional prompt to also block.
- Group: mute group; block is peer-scoped (member), not “block group ciphertext” globally — document group admin≠moderation server.
- Already blocked ID → invite/add contact rejected.

## Architecture

- Flutter: conversation settings / safety actions
- Local sealed store for mute/block lists (crypto IDs only)
- Report → existing antispam report path (FEAT-010); no plaintext message upload to a moderator

Dependencies: FEAT-010, FEAT-070, FEAT-072 (honor mute).

## Public APIs / UI Surfaces

- Actions: Mute / Unmute, Block / Unblock, Report
- Blocked list screen (IDs + local labels only)
- Errors: `REPORT_FAILED`, `NOT_FOUND`

## Security and Privacy

- Store only crypto IDs and local prefs — no phone numbers or emails
- Reports must not attach plaintext message bodies or PII
- Operators cannot read report content beyond opaque spam signals already in FEAT-010

## Configuration, Limits, and TTLs

- Report rate limits per FEAT-010
- None otherwise

## Testing

- Unit: mute suppresses notification hook; block drops inbound UI and outbound send
- Integration: report increments difficulty path with mock antispam
- No PII in report payloads (assert)

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A; `_config/phases/01_PHASE_1_IDENTITY_TRUST.md`
- Tasks: TASK-075
- Changelog: Unreleased FEAT-075

## How to Operate / Debug

1. Mute conversation → push suppressed; unmute restores.
2. Block peer → inbound hidden/rejected; unblock restores.
3. Report → confirm antispam difficulty path; never expect human moderator plaintext.
