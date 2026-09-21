# Session questionnaire

Fill before starting a multi-stage run. Agents: ask only missing items (one clarifying question at a time if blocked).

## Work item

- **Goal (one sentence):** Complete Sprint 1 crypto core: secure key storage, BIP-39, and Shamir recovery.
- **FEAT ID** (existing or next): FEAT-003, FEAT-004, FEAT-005
- **TASK ID** (existing or next): TASK-003, TASK-004, TASK-005
- **ADR needed?** Yes — ADR-001 identity seal in crypto / persist in storage
- **Phase / sprint file** under `_config/phases/` or `_config/sprints/`: `_config/sprints/07_SPRINT_1_TASKS.md`

## Constraints

- Must not contradict Accepted ADRs in `_config/architecture-decisions.md` and `_config/adr/`
- Security-sensitive? (crypto, identity, routing, storage of secrets): Yes
- Platforms in scope: crates only (`sovereign-crypto`, `sovereign-storage`); no empty stub crates

## Stage plan

- [x] `01_spec`
- [x] `02_implement`
- [ ] `03_verify`

## Review gates

- Human reviewed `stages/01_spec/output/` before promote: Yes (user said proceed; FEAT-002 accepted)
- Promoted into `_config/features|tasks|adr`: Yes
