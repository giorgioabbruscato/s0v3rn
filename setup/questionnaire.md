# Session questionnaire

Fill before starting a multi-stage run. Agents: ask only missing items (one clarifying question at a time if blocked).

## Work item

- **Goal (one sentence):** Implement Sprint 2 Task 2.1 safety-number generation (HMAC-SHA512 → 6 emoji + 4 digits) in `sovereign-crypto`.
- **FEAT ID** (existing or next): FEAT-008 — Done
- **TASK ID** (existing or next): TASK-008 — Done
- **ADR needed?** No
- **Phase / sprint file** under `_config/phases/` or `_config/sprints/`: `_config/sprints/08_SPRINT_2_TASKS.md` Task 2.1

## Constraints

- Must not contradict Accepted ADRs in `_config/architecture-decisions.md` and `_config/adr/`
- Security-sensitive? (crypto, identity, routing, storage of secrets): Yes (public keys only)
- Platforms in scope: `crates/sovereign-crypto` only; Flutter UI deferred

## Stage plan

- [x] `01_spec`
- [x] `02_implement`
- [x] `03_verify`

## Active stage / next tick

- **Active stage:** next — Sprint 2 Task 2.3 PoW (skip 2.2 Flutter until `mobile/` exists)
- **Last finished:** FEAT-008 / TASK-008 safety numbers
- **Continue?** Yes — create FEAT-009 / TASK-009 for PoW engine

## Review gates

- Human reviewed `stages/01_spec/output/` before promote: Proceed authorized (Phase 1 algorithm fixed)
- Promoted into `_config/features|tasks|adr`: Yes
