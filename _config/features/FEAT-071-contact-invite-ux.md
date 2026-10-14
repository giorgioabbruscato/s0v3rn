# FEAT-071: Contact invite UX (Sov_ ID / QR / deep link)

**ID:** FEAT-071  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

SovereignChat has no phone-number directory. Users need a clear way to start chats by sharing a `Sov_` ID, QR, or deep link so mass-market and company users can find each other without PII address books.

## Behavior

Happy path: user opens Invite / Add contact; shows their `Sov_` ID and QR; can copy ID or share a deep link; pastes or scans another party’s ID/QR; confirms; starts or opens a 1:1 conversation (FEAT-070) after prekey/X3DH as needed.

Edge cases:

- Invalid or malformed ID → reject with safe error; no network oracle leaking existence beyond existing federation lookup rules.
- Federation user lookup fails (FEAT-043/050) → show “unreachable / unknown home server” without suggesting phone recovery.
- Deep link opened cold → route through unlock then invite confirm.
- QR camera denied → fall back to paste ID only.

## Architecture

- Flutter: invite/share screens under `mobile/lib/chat/` or `mobile/lib/invite/`
- Identity: FEAT-002 `Sov_` IDs; verification QR patterns may be reused carefully (distinct from safety-number verify UX where needed)
- Lookup: federation home-server lookup only (FEAT-043); no global username registry with PII

Data flow: display local ID → peer shares ID/QR/link → parse → optional federation lookup → prekey fetch → session → conversation row.

Dependencies: FEAT-002, FEAT-011 (QR primitives), FEAT-039, FEAT-043, FEAT-070.

## Public APIs / UI Surfaces

- Screens: `InviteShareScreen`, `AddContactScreen` (paste/scan)
- Primary invite URL: `https://invite.sovereign.chat/u/<Sov_ID>` (App Links / Universal Links — TASK-098)
- Secondary custom scheme: `sovereign://u/<Sov_ID>` (spoofable; unlock-then-confirm required)
- Errors: `INVALID_ID`, `LOOKUP_FAILED`, `CAMERA_DENIED`

## Security and Privacy

- No phone book / contact sync
- Do not log full invite deep links with tokens if any one-time tokens are added later; Wave A uses ID-only links
- Sharing an ID is intentional discovery; UI must warn that IDs are persistent identifiers

## Configuration, Limits, and TTLs

- None beyond existing prekey/rate limits (FEAT-039/010)

## Testing

- Widget tests: parse valid/invalid IDs; QR encode/decode round-trip with fixtures
- Manual: two devices add via QR and via paste
- `flutter test` green; no PII in test artifacts

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A; `_config/phases/01_PHASE_1_IDENTITY_TRUST.md`
- Tasks: TASK-071
- Changelog: Unreleased FEAT-071

## How to Operate / Debug

1. Identity screen shows `Sov_` ID; Invite shares QR.
2. Add contact → paste peer ID → conversation appears.
3. If lookup fails, verify node federation config and peer home server — not client address books.
