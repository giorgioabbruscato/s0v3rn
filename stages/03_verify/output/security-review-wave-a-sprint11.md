# Security review — Wave A + Sprint 11 soft-gap work (local)

**Date:** 2026-10-14  
**Scope:** Uncommitted→landed FEAT-069–077, ADR-003/004, FEAT-067/068 promote, push stubs, FFI bridges, dead-code cleanup  
**Not:** External auditor engagement / M6 marketing sign-off (human [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7))

## Method

Reviewed diffs against `_config/security.md` and project invariants: no Dart/JS crypto, dumb-node, no PII/keys in logs, wake-only push (ADR-003), fail-closed errors.

## Findings

| ID | Severity | Finding | Disposition |
|----|----------|---------|-------------|
| S1 | Info | Mobile `FixtureMessageCryptoBridge` / `FixtureMediaPickerBridge` are CI markers, not AEAD | Documented soft gap; `Native*Bridge` MethodChannel + `_config/ffi-flutter-message.md`; do not claim production crypto until cdylib linked |
| S2 | Low | Desktop `ensure_local_session` uses OsRng root without X3DH peer binding | Documented residual; production must call `establish_session` with X3DH-derived secret; smoke-only until prekey fetch |
| S3 | Info | Tauri GUI boot calls `identity_create({ pin: "1234" })` when no snapshot | Host smoke convenience; production unlock UX must collect PIN; memory store default in Tauri host (OS keychain path still `os_keychain_store()`) |
| S4 | Info | `Shell::session_root` exposes shared root for loopback tests | Test/debug surface; not exported to WebView commands |
| S5 | Pass | `desktop/ui/index.html` has no `crypto.subtle` / JS AEAD | Asserted in unit test |
| S6 | Pass | Push path: forbidden keys, wake-only validate, mock truncates token fingerprint; REST register never logs token | ADR-003 aligned |
| S7 | Pass | Server remains dumb relay for message ciphertext; push register stores opaque device id + token only | No plaintext message store on push |
| S8 | Pass | Desktop smoke `println!` prints status only (public_id not dumped; no PIN/ciphertext) | OK |
| S9 | Pass | FEAT-067/068 protocols forbid names/phones/face photos / device serials tied to people | Soft gap docs only |

## Residual risks (not claiming external audit Done)

1. Linked mobile cdylib not present — fixture fallback must not ship as production default without channel health check / kill-switch.
2. Live FCM/APNs credentials and device tokens — stubs only; misconfigured real providers could still accept non-wake payloads if future code bypasses `validate_wake_only` (guard remains in stubs).
3. Optional CI WebKit matrix untested OS — macOS `tauri build` evidence only (#12 residual).

## Conclusion

No Critical/High blockers found in agent-landed Wave A / Sprint 11 code for merge. Soft gaps are documented; **external security review remains human-owned**.

## Related

- `_config/security.md` · ADR-003 · `_config/ffi-flutter-message.md`
- FEAT-069–077 · FEAT-067/068 soft gaps
