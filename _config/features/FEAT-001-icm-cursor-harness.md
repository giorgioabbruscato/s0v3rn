# FEAT-001: Cursor-centric ICM harness

**ID:** FEAT-001  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Cursor agents were loading a flat `docs/` tree and risked dumping too much context. Contributors need a layered, Cursor-native way to navigate specs, implement, and verify without a Claude-centric entry file.

## Behavior

Agents start at `.cursorrules` → `AGENTS.md` → `CONTEXT.md` → an ICM stage (`01_spec`, `02_implement`, `03_verify`). Stable reference lives under `_config/`. Drafts live under `stages/*/output/` and are promoted into `_config/features|tasks|adr/` after review.

Failure behavior: if living docs are missing required headings or FEAT/TASK links, `scripts/check_documentation.py` fails. Architecture violations fail `scripts/validate_architecture.py`.

## Architecture

No runtime crates. Harness files at repository root and under `_config/`, `stages/`, `setup/`, `.cursor/rules/`. Validation scripts under `scripts/`.

Data flow: human/agent picks stage → loads only listed Layer 3 inputs → writes Layer 4 output → promotes docs → implements code outside `stages/` → runs verify gates.

Dependencies: none beyond Python 3 for gate scripts.

## Public APIs / UI Surfaces

None (documentation and Cursor navigation only).

Errors operators observe: non-zero exit from documentation or architecture scripts.

## Security and Privacy

No secrets in harness markdown. Scripts must not log PII or keys. Historical ADR content remains read-only under `_config/architecture-decisions.md`.

## Configuration, Limits, and TTLs

None.

## Testing

- `python3 scripts/check_documentation.py`
- `python3 scripts/validate_architecture.py`
- Manual: open `AGENTS.md` and confirm no `docs/` or `CLAUDE.md` entry points

## Related Documents

- ADRs: `_config/architecture-decisions.md` (harness does not change Accepted product ADRs)
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md`
- Tasks: TASK-001
- Changelog: Unreleased item referencing FEAT-001

## How to Operate / Debug

1. Read `AGENTS.md` and `CONTEXT.md`.
2. Confirm living docs under `_config/features` and `_config/tasks`.
3. Re-run the two Python gate scripts.
4. If path confusion remains, check `.cursor/rules/icm-navigation.mdc`.
