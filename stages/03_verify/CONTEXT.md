# Stage 03: Verify

## Inputs

### Layer 4 (working — execution-specific)

- `stages/02_implement/output/` — implementation notes
- `output/` — prior verify notes

### Layer 3 (reference — stable)

- `_config/features/`, `_config/tasks/`, `_config/adr/` for the work item
- `_config/conventions.md`
- `_config/testing.md`
- `_config/architecture.md`

## Process

1. Run `python3 scripts/validate_architecture.py`.
2. Run `python3 scripts/check_documentation.py`.
3. Run `pre-commit run --all-files` when hooks are installed.
4. In CI (or before release): `bash scripts/check_coverage.sh`.
5. Update `CHANGELOG.md` Unreleased with `FEAT-XXX` or `TASK-XXX`.
6. Write a short verify summary to `output/verify-notes.md`.

## Outputs

- `output/verify-notes.md` — command results, remaining gaps, PR checklist status
- Updated `CHANGELOG.md` when work is ready to ship

## Quality Criteria

- Both Python gate scripts exit 0
- Unreleased changelog items cite FEAT/TASK IDs
- DoD: code + tests + coverage thresholds + complete docs + lint + architecture check
