# Mobile security audit → remediation TASK checklist

**Source audit:** [mobile-security-audit.md](./mobile-security-audit.md) (2026-10-14)  
**Umbrella feature (promoted):** [`_config/features/FEAT-087-mobile-masvs-audit-remediation.md`](../../../_config/features/FEAT-087-mobile-masvs-audit-remediation.md)  
**Authoritative TASK index:** [`_config/sprints/16_MOBILE_MASVS_TASKS.md`](../../../_config/sprints/16_MOBILE_MASVS_TASKS.md)  
**TASK location:** promoted to `_config/tasks/` (drafts remain under `stages/01_spec/output/` as historical copies)  
**Status:** FEAT/TASK-087…103 = `Proposed` until implement ticks  

IDs start at **087** so they do not collide with API-audit FEAT/TASK-078…086.

## Counts by priority

| Priority | TASK count | Findings covered |
|----------|------------|------------------|
| Critical | 1 | M-01, M-02 (coalesced) |
| High | 4 | M-03, M-04, M-05, M-06 |
| Medium | 8 | M-07, M-08+M-18, M-09, M-10, M-11, M-12, M-13, M-14 |
| Low | 4 | M-15, M-16, M-17, M-21 |
| **Total** | **17** | |

## Checklist (authoritative links → `_config/`)

### Critical / High

- [ ] **TASK-087** — [Wire Rust FFI crypto; fail closed](../../../_config/tasks/TASK-087-wire-rust-ffi-fail-closed.md) — M-01, M-02 — Critical
- [ ] **TASK-088** — [PIN attempt lockout](../../../_config/tasks/TASK-088-pin-attempt-lockout.md) — M-03 — High
- [ ] **TASK-089** — [Release signing upload key](../../../_config/tasks/TASK-089-release-signing-upload-key.md) — M-04 — High (human secrets for store keys)
- [ ] **TASK-090** — [Certificate pinning](../../../_config/tasks/TASK-090-certificate-pinning.md) — M-05 — High
- [ ] **TASK-091** — [Android allowBackup false](../../../_config/tasks/TASK-091-android-allow-backup-false.md) — M-06 — High

### Medium

- [ ] **TASK-092** … **TASK-099** — see [`16_MOBILE_MASVS_TASKS.md`](../../../_config/sprints/16_MOBILE_MASVS_TASKS.md)

### Low

- [ ] **TASK-100** … **TASK-103** — see [`16_MOBILE_MASVS_TASKS.md`](../../../_config/sprints/16_MOBILE_MASVS_TASKS.md)

## Promotion path

1. ~~Human review drafts in `stages/01_spec/output/`~~ → promoted
2. ~~Promote FEAT-087 + TASK-087…103 to `_config/`~~ → Done
3. Implement via `stages/02_implement` against promoted docs (start TASK-087)
