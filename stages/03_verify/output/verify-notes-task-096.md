# Verify notes — TASK-096 sensitive clipboard

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_sensitive_clipboard.sh
cd mobile && flutter test test/sensitive_clipboard_test.dart test/invite_ux_test.dart
```

## Device lab (human / soft gap)

### Android 13+

1. Copy ID from Invite screen.
2. Open system clipboard overlay — content should be marked / redacted as sensitive.
3. Wait ~60s (or leave app) — clip should clear via Dart timer / user paste window.

### iOS

1. Copy ID / deep link.
2. Confirm pasteboard expires (~60s) or becomes empty after TTL.
3. Confirm snackbar warns about untrusted apps.

## Invariant

Recovery phrases / PIN / sealed blobs have **no** `SensitiveClipboardKind` and must not call this helper.
