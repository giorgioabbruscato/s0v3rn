# Verify notes — TASK-098 App Links / Universal Links

**Date:** 2026-10-15

## Automated

```bash
./scripts/check_app_links.sh
cd mobile && flutter test test/invite_ux_test.dart test/pending_invite_host_test.dart
```

## Soft gap — association hosting

Publish templates from `_config/ops/association/` to `invite.sovereign.chat` with
real SHA-256 / Team ID before store verification. Until then, custom scheme +
HTTPS intent filters are registered but OS verification may fail.

## Device lab (human)

1. Host assetlinks + AASA (or use debug overrides).
2. Open `https://invite.sovereign.chat/u/Sov_…` from another app → SovereignChat.
3. Unlock → confirm dialog → Continue → Start chat (never auto-add).
4. Sibling app registering `sovereign://` cannot silently add contacts in this app.
