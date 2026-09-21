# Development Workflow

Step-by-step process for humans and Cursor agents. Architecture source of truth: `_config/architecture-decisions.md` plus `_config/adr/`. Living behavior: `_config/features/` and `_config/tasks/`.

This repo uses **ICM stages**. See `AGENTS.md` and `CONTEXT.md`.

## Implementation loop (maps to stages)

1. **Route** — open `CONTEXT.md`; pick `01_spec`, `02_implement`, or `03_verify` (or all three in order).
2. **Questionnaire** — fill `setup/questionnaire.md` when the work item is unclear.
3. **Spec (`01_spec`)** — search `_config/architecture-decisions.md`, `_config/adr/`, features, tasks, and the relevant phase/sprint under `_config/`. Draft ADR/FEAT/TASK in `stages/01_spec/output/`. After human review, **promote** into `_config/`.
4. **Implement (`02_implement`)** — Red: failing tests. Green: minimum code. Refactor to Clean Code. Sync `///` and feature markdown.
5. **Verify (`03_verify`)**:

   ```bash
   python3 scripts/validate_architecture.py
   python3 scripts/check_documentation.py
   pre-commit run --all-files
   bash scripts/check_coverage.sh   # required in CI; optional locally (slow)
   ```

6. **Changelog and PR** — Unreleased entry with `FEAT-XXX` or `TASK-XXX`. Complete the review checklist (docs + tests + coverage).

## Sprint checks

Synthesized from `_config/sprints/` Definition of Done files and `_config/testing.md`. Record velocity, bugs found, and coverage each sprint.

### Pre-sprint

- [ ] Sprint goal and tasks have `TASK-*.md` files under `_config/tasks/` linked to features
- [ ] Related ADRs are Accepted or explicitly Proposed
- [ ] Test strategy for the sprint is listed in each task’s Test Plan
- [ ] “Could someone new understand this feature from markdown only?” is answerable for carry-over work

### During sprint

- [ ] TDD for new production code
- [ ] No PII in logs; crypto stays in Rust
- [ ] Architecture and documentation scripts stay green
- [ ] Threat modeling notes for security-sensitive tasks
- [ ] Agents load only the active stage’s Layer 3 inputs

### Post-sprint

- [ ] All committed tasks: tests passing, docs complete, CHANGELOG updated
- [ ] Unit coverage ≥ 80% (crypto 100% when that crate is in scope)
- [ ] Metrics recorded: velocity, bugs found, coverage
- [ ] Demo against sprint acceptance criteria
- [ ] Docs review: a reader can follow each delivered feature without the code

## Quality gates (from testing strategy)

1. Lint and format (fail fast)
2. Unit tests
3. Integration tests (when the tree exists)
4. Security scan (dependencies + code) in CI
5. Architecture + documentation scripts
6. Coverage thresholds
7. Staging e2e before production

## Local commands

```bash
python3 scripts/validate_architecture.py
python3 scripts/check_documentation.py
bash scripts/check_coverage.sh
pip install pre-commit && pre-commit install
pre-commit run --all-files
```

Coverage is **not** a default pre-commit hook (too slow). Run `scripts/check_coverage.sh` in CI and before release.
