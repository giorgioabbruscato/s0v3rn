# FEAT-074: In-chat media send and view

**ID:** FEAT-074  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

File encryption, tiers, and IPFS paths are Done (FEAT-031–035/049), but users cannot pick, send, or view media inside a conversation. Wave A needs in-chat media UX on top of existing crypto.

## Behavior

Happy path: in a thread, user picks an image/file within tier limits; client encrypts (FEAT-031+), uploads/distributes per tier; message bubble shows thumbnail/placeholder; peer downloads, decrypts, and views in-thread; progress indicators for large files.

Edge cases:

- Oversize / wrong tier → reject before upload with clear limit message.
- Download fail / erasure insufficient → safe error; retry.
- Missing gallery permission → explain and fall back to files picker if available.
- TTL expiry → media unavailable; bubble shows expired state.

## Architecture

- Flutter: media picker + bubble + viewer in `mobile/lib/chat/media/`
- Crypto/network: FEAT-031–035, FEAT-049 live IPFS; group file path FEAT-035
- No Dart cryptography; progress callbacks from Rust/FFI or existing bridges

Data flow: pick → chunk/encrypt → tier route → ciphertext message reference in thread → peer fetch → decrypt → render.

Dependencies: FEAT-031–035, FEAT-049, FEAT-070.

## Public APIs / UI Surfaces

- Composer attachment affordance; `MediaBubble`; full-screen viewer
- Errors: `FILE_TOO_LARGE`, `UPLOAD_FAILED`, `DECRYPT_FAILED`, `EXPIRED`

## Security and Privacy

- Thumbnails generated locally after decrypt or from sealed local cache — never from server plaintext
- Do not log file names if they contain PII beyond user intent; prefer opaque content ids in logs
- Same TTL/swarm rules as file FEATs

## Configuration, Limits, and TTLs

- Enforce existing Small/Medium/Large tier limits (FEAT-033)
- Local media cache size cap documented in TASK

## Testing

- Unit: tier gate; bubble states
- E2E: send image 1:1 against local node + IPFS test path
- CI may use fixture ciphertext without real camera roll

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: Post-M6 Wave A; file phases in `_config/phases/03_PHASE_3_CRYPTO_PROTOCOL.md`
- Tasks: TASK-074
- Changelog: Unreleased FEAT-074

## How to Operate / Debug

1. Attach image under Small tier → peer opens bubble → views.
2. On failure, check IPFS/tier config; inspect content id not plaintext path.
3. Clear local media cache from settings if disk pressure.
