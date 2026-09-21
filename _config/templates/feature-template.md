# Feature template

Copy to `_config/features/FEAT-XXX-<slug>.md` (or draft under `stages/01_spec/output/` then promote). Keep every heading. Replace bracketed text.

# FEAT-XXX: [Short title]

**ID:** FEAT-XXX  
**Status:** Proposed  
**Owners:** [names]  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Who is this for, what problem does it solve, and why does SovereignChat need it?

## Behavior

Happy path, in plain language.

Edge cases and failure behavior (timeouts, missing keys, offline, rejected signatures).

## Architecture

Crates and modules involved (must match Accepted ADRs).

Data flow from user action or network event to storage and back.

Dependencies (workspace crates and notable third-party libraries).

## Public APIs / UI Surfaces

Signatures, routes, or screens. Include examples.

Errors the caller can observe (types and when they occur).

## Security and Privacy

Keys, PII, logging, threat notes. What must never be stored or logged.

## Configuration, Limits, and TTLs

Defaults, bounds, and retention. Write “None” if not applicable.

## Testing

How to verify. Coverage expectations. Paths of related tests.

## Related Documents

- ADRs: [ADR-XXX or `_config/architecture-decisions.md` section]
- Phase / sprint: [`_config/phases/...` or `_config/sprints/...`]
- Tasks: [TASK-XXX]
- Changelog: Unreleased item referencing FEAT-XXX

## How to Operate / Debug

How an operator or future developer inspects, recovers, or rolls back this feature without reading the entire codebase.
