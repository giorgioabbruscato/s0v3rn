# Workspace Routing (Layer 1)

## Available Stages

1. **01_spec** — Architecture decisions, feature docs, task docs (draft then promote)
2. **02_implement** — TDD and production code against promoted FEAT/TASK
3. **03_verify** — Architecture/documentation/coverage gates, CHANGELOG, PR readiness

## Shared Resources

- `_config/` — Layer 3 global (conventions, security, architecture, phases, sprints, templates, living features/tasks/adr)
- `setup/` — Session questionnaire
- `scripts/` — `validate_architecture.py`, `check_documentation.py`, `check_coverage.sh`
- `.cursorrules` / `.cursor/rules/` — Cursor always-on constraints

## Flow

```text
setup/questionnaire (if needed)
  → 01_spec/output (drafts)
  → human review
  → promote to _config/features|tasks|adr
  → 02_implement (code + tests)
  → 03_verify (gates + CHANGELOG)
```

Each stage’s `output/` is a review gate. Do not skip promotion from stage 01 drafts into `_config/` before treating docs as authoritative for implementation.

## How to choose a stage

| User ask | Stage |
|----------|--------|
| New feature/task/ADR, clarify requirements | `01_spec` |
| Implement or fix against an existing FEAT/TASK | `02_implement` |
| Make green, PR checklist, changelog | `03_verify` |
| Full feature from scratch | Run 01 → 02 → 03 in order |
