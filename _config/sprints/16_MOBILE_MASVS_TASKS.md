# Mobile MASVS L2 audit remediation — TASK index (promoted)

**Source audit:** `stages/03_verify/output/mobile-security-audit.md` (2026-10-14)  
**Umbrella:** [FEAT-087](../features/FEAT-087-mobile-masvs-audit-remediation.md)  
**Status:** Promoted to `_config/features/` + `_config/tasks/` (autonomous implement loop).  
**Authoritative specs:** links below point at `_config/`.

| FEAT | Scope | Status |
|------|--------|--------|
| [FEAT-087](../features/FEAT-087-mobile-masvs-audit-remediation.md) | Mobile MASVS L2 hardening (M-01–M-18 + Low) | **Done** |

IDs **087…103** follow API-audit FEAT/TASK-078…086 without collision.

## Critical / High (block production E2EE claims)

| # | Remediation | Findings | TASK | Priority | Status |
|---|-------------|----------|------|----------|--------|
| 1 | Wire Rust FFI crypto; fail closed | M-01, M-02 | [087](../tasks/TASK-087-wire-rust-ffi-fail-closed.md) | Critical | **Done** (Android cdylib packaged; iOS Xcode soft-gap + CI) |
| 2 | PIN attempt lockout | M-03 | [088](../tasks/TASK-088-pin-attempt-lockout.md) | High | **Done** |
| 3 | Release signing upload key | M-04 | [089](../tasks/TASK-089-release-signing-upload-key.md) | High | **Done** (agent scaffolding; human key [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13) / store [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)) |
| 4 | Certificate pinning | M-05 | [090](../tasks/TASK-090-certificate-pinning.md) | High | **Done** |
| 5 | Android `allowBackup=false` | M-06 | [091](../tasks/TASK-091-android-allow-backup-false.md) | High | **Done** |

## Medium (L2 hardening)

| # | Remediation | Findings | TASK | Priority | Status |
|---|-------------|----------|------|----------|--------|
| 6 | Screenshot / app-switcher protection | M-07 | [092](../tasks/TASK-092-screenshot-app-switcher-protection.md) | Medium | **Done** |
| 7 | NSC cleartext deny + HTTPS-only release | M-08, M-18 | [093](../tasks/TASK-093-nsc-cleartext-https-only-release.md) | Medium | **Done** |
| 8 | Android secure storage options | M-09 | [094](../tasks/TASK-094-android-secure-storage-options.md) | Medium | **Done** |
| 9 | Wire `local_auth` biometric | M-10 | [095](../tasks/TASK-095-wire-local-auth-biometric.md) | Medium | **Done** |
| 10 | Sensitive clipboard hardening | M-11 | [096](../tasks/TASK-096-sensitive-clipboard-hardening.md) | Medium | **Done** |
| 11 | Sealed conversation persistence | M-12 | [097](../tasks/TASK-097-sealed-conversation-persistence.md) | Medium | **Done** |
| 12 | App Links / Universal Links | M-13 | [098](../tasks/TASK-098-app-links-universal-links.md) | Medium | **Done** |
| 13 | Integrity checker policy | M-14 | [099](../tasks/TASK-099-integrity-checker-policy.md) | Medium | **Done** |

## Low

| # | Remediation | Findings | TASK | Priority | Status |
|---|-------------|----------|------|----------|--------|
| 14 | Argon2id params review | M-15 | [100](../tasks/TASK-100-argon2id-params-review.md) | Low | **Done** |
| 15 | R8 + Dart obfuscation | M-16 | [101](../tasks/TASK-101-r8-dart-obfuscation.md) | Low | **Done** |
| 16 | Release INTERNET + ATS alignment | M-17 | [102](../tasks/TASK-102-release-internet-ats-alignment.md) | Low | **Done** |
| 17 | Phase 5 checklist alignment | M-21 | [103](../tasks/TASK-103-phase5-checklist-alignment.md) | Low | **Done** |

## Intentionally no TASK

| Finding | Severity | Reason |
|---------|----------|--------|
| M-19 | Info | Positive (no WebViews); monitor |
| M-20 | Info | Positive (no hardcoded secrets); CI scanning |
| Backend AuthN / mTLS | Medium | Covered by FEAT-078 server work |

## Next implement

Sprint 13 engineering **closed** (TASK-087…103 Done). No further agent TASK under FEAT-087.

Human-owned residuals: [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7)/[#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8)/[#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9); TASK-089 upload key [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13); device-lab soft gaps on FEAT-060 / TASK-092 / TASK-102.
