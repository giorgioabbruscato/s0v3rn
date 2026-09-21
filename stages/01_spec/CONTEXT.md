# Stage 01: Spec

## Inputs

### Layer 4 (working — execution-specific)

- `output/` — previous drafts for this work item (if any)
- `setup/questionnaire.md` — filled answers for this session

### Layer 3 (reference — stable)

- `_config/templates/feature-template.md`
- `_config/templates/task-template.md`
- `_config/templates/adr-template.md`
- `_config/architecture-decisions.md` (historical Accepted ADRs — do not rewrite)
- `_config/adr/` (newer ADRs)
- `_config/conventions.md`
- Matching `_config/phases/` or `_config/sprints/` file for the work item
- Existing `_config/features/` and `_config/tasks/` if amending

## Process

1. Confirm whether an architectural decision is needed; if yes, draft ADR from the template.
2. Draft or amend FEAT and TASK markdown from templates (all required headings).
3. Write drafts only under `stages/01_spec/output/`.
4. Stop for human review. After approval, **promote** files into `_config/features/`, `_config/tasks/`, and/or `_config/adr/` (do not leave authoritative docs only in `output/`).

## Outputs

- `FEAT-XXX-<slug>.md` → `output/` then promote to `_config/features/`
- `TASK-XXX-<slug>.md` → `output/` then promote to `_config/tasks/`
- `ADR-XXX-<slug>.md` → `output/` then promote to `_config/adr/` (when architectural)

## Quality Criteria

- Every required template heading present
- TASK references FEAT; FEAT references ADR-XXX or `_config/architecture-decisions.md`
- No contradiction of Accepted ADRs
- A new reader understands the work from markdown alone
