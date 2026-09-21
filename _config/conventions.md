# Conventions (Layer 3)

**Audience:** a new engineer, reviewer, or stakeholder who has not read the source.  
**Language:** English.  
**Rule:** if the markdown does not explain it, the work is not done.

Historical specifications live under `_config/phases/`, `_config/sprints/`, `_config/project-overview.md`, `_config/deployment.md`, `_config/testing.md`, and `_config/architecture-decisions.md`. Do **not** rewrite historical ADR text in `architecture-decisions.md`. New decisions go in `_config/adr/`. New behavior goes in `_config/features/` and `_config/tasks/`.

Drafts may start in `stages/01_spec/output/`; after human review they must be **promoted** into `_config/`.

## Purpose

Every feature and every task must be understandable from documentation alone:

- what it is and why it exists
- how it behaves (success and failure)
- where it lives in the architecture
- how to use it (APIs, UI, operations)
- how it is secured and how it is tested
- which ADRs, sprints, and changelog entries it belongs to

Code comments (`///`) document the public surface. Markdown documents the product and the work. Both are required.

## File layout

| Kind | Path | ID format |
|------|------|-----------|
| Feature | `_config/features/FEAT-XXX-<slug>.md` | `FEAT-001` |
| Task | `_config/tasks/TASK-XXX-<slug>.md` | `TASK-001` |
| New ADR | `_config/adr/ADR-XXX-<slug>.md` | `ADR-001` |
| Feature template | `_config/templates/feature-template.md` | copy, do not edit in place |
| Task template | `_config/templates/task-template.md` | copy, do not edit in place |
| ADR template | `_config/templates/adr-template.md` | copy, do not edit in place |

Use zero-padded three-digit IDs. Next ID is the maximum existing ID plus one.

## Completeness bar

A reviewer must be able to answer “yes” to: **Could someone new understand this without opening the implementation?**

Copy every required heading from the templates. `scripts/check_documentation.py` fails if headings, FEAT/TASK links, ADR references, crate mentions, or CHANGELOG IDs are missing.

## When to write

1. New user-visible or module-visible behavior → new or updated **feature** doc (stage `01_spec`)
2. Any implementation work item → **task** doc linked to a feature
3. Architectural choice → **ADR** before code
4. Same pull request as the code and tests → docs + `CHANGELOG.md` Unreleased line with `FEAT-XXX` or `TASK-XXX`

## TDD and Clean Code

- Tests before production code (Red-Green-Refactor), except trivial getters/setters
- Functions under 50 lines, at most 3 parameters, descriptive names, no redundant comments
- Unit coverage ≥ 80% (`cargo tarpaulin --fail-under 80`); `sovereign-crypto` ≥ 100%
- Flutter: `flutter test --coverage` when `mobile/` exists
- Definition of Done: code + tests + coverage + complete docs + review + CI
- Library errors: typed `Result` (`thiserror`). Binaries may use `anyhow`. Fail secure: errors must not leak secrets.

## In-code documentation

Public Rust and Dart APIs need `///` (or `//!` for modules) covering:

- what the API does
- at least one example
- error cases
- security notes when secrets, identity, crypto, or network are involved

## Enforcement

```bash
python3 scripts/check_documentation.py
python3 scripts/validate_architecture.py
```

These checks run in pre-commit. Missing documentation is a harness violation, same severity as missing tests.

## ICM context loading

Cursor agents load only the Layer 3 files listed in the active `stages/*/CONTEXT.md`. Do not load the entire `_config/` tree unless the stage contract requires a specific file.
