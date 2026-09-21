# Stage 02: Implement

## Inputs

### Layer 4 (working — execution-specific)

- `stages/01_spec/output/` — only if drafts were approved but not yet promoted (prefer promoted copies)
- `output/` — implementation notes from prior runs of this stage

### Layer 3 (reference — stable)

- Promoted `_config/features/FEAT-*.md` and `_config/tasks/TASK-*.md` for this work
- Related `_config/adr/ADR-*.md` and sections of `_config/architecture-decisions.md`
- `_config/architecture.md`
- `_config/security.md`
- `_config/conventions.md`
- `_config/testing.md` (test expectations)

## Process

1. Read the promoted FEAT/TASK; do not invent undocumented behavior.
2. Write failing tests first (Red), then minimal code (Green), then refactor (Clean Code limits).
3. Keep crypto in Rust (`sovereign-crypto` / FFI); never reimplement in Dart/TS.
4. Document public APIs with `///` (examples, errors, security) and keep FEAT markdown in sync.
5. Record a short file list or local notes in `output/` (not a substitute for FEAT/TASK).

## Outputs

- Production code and tests under `crates/`, `server/`, `mobile/`, `desktop/`, `web/`, `tests/` (outside `stages/`)
- `output/implement-notes.md` — optional notes (paths touched, open questions)

## Quality Criteria

- TDD followed except trivial getters/setters
- No contradiction of Accepted ADRs or crate graph in `_config/architecture.md`
- No PII/keys/secrets in logs
- Feature/task docs still complete and accurate
