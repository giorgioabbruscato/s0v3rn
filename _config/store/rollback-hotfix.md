# Rollback / hotfix packaging path

## Mobile

1. Keep previous store version live until hotfix AAB/IPA is approved.
2. Bump `mobile/pubspec.yaml` version (`+build`) for each upload candidate.
3. Hotfix: security/integrity only if possible; otherwise full rebuild from tagged git SHA.
4. Document rolled-back SHA in release notes (no PII).
5. If sealed-identity migration is involved, prefer forward-fix; never ship debug key material.

## Server / node (companion)

- Prefer config rollback + container image pin; not part of store binary.
- No production cloud deploy from this packaging pack.

## Evidence

Record: previous version → new version → git SHA → who uploaded (human handle only, no personal email in git).
