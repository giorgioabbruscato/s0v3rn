# TASK-001: Restructure repository to Cursor-centric ICM

**ID:** TASK-001  
**Feature:** FEAT-001  
**Sprint:** none (harness)  
**Status:** Done  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Replace the top-level `docs/` tree with ICM `_config/` + `stages/`, add Cursor entry points (`AGENTS.md`, updated `.cursorrules` / `.cursor/rules/`), and point gate scripts at the new paths.

## Acceptance Criteria

- [x] No top-level `docs/` directory
- [x] No `CLAUDE.md`; Layer 0 is `AGENTS.md` + Cursor rules
- [x] Historical specs under `_config/` (phases, sprints, architecture-decisions, etc.)
- [x] Stages `01_spec`, `02_implement`, `03_verify` each have `CONTEXT.md`, `references/`, `output/`
- [x] `scripts/check_documentation.py` uses `_config/features` and `_config/tasks`
- [x] `python3 scripts/validate_architecture.py` and `check_documentation.py` exit 0

## Scope

**In**

- ICM scaffolding, migration of markdown, harness/rule/script updates

**Out**

- Application crates / product feature implementation
- Rewriting Accepted ADR normative text beyond path updates

## Files and Crates

`AGENTS.md`, `CONTEXT.md`, `_config/**`, `stages/**`, `setup/questionnaire.md`, `.cursorrules`, `.cursor/rules/**`, `scripts/check_documentation.py`, `CONTRIBUTING_AI.md`, `DEVELOPMENT_WORKFLOW.md`, `CHANGELOG.md`

## Implementation Notes

Follow ICM Layer 0–4. Cursor-centric: never introduce `CLAUDE.md`. Promote living docs into `_config/` after stage 01.

## Test Plan

Run both Python gate scripts. Grep for residual top-level `docs/` path requirements in harness files.

## Documentation Updates

`_config/features/FEAT-001-icm-cursor-harness.md`, this task, `_config/conventions.md`, `AGENTS.md`, `CHANGELOG.md`.

## Definition of Done

- [x] Code (harness markdown + scripts)
- [x] Tests (gate scripts green; no app unit tests in scope)
- [x] Coverage meets harness thresholds (N/A — no crates yet)
- [x] Feature/task docs complete (`_config/conventions.md`)
- [x] Public APIs have `///` with examples, errors, security notes (N/A)
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] `python3 scripts/validate_architecture.py` and `python3 scripts/check_documentation.py` pass
