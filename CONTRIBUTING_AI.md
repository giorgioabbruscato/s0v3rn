# Contributing (Cursor agents)

Guide for Cursor Agent and other models in this repository. Humans may follow it as well.

This workspace is **Cursor-centric ICM**. Entry: `.cursorrules` → `AGENTS.md` → `CONTEXT.md` → active stage. There is no `CLAUDE.md`.

## 1. Read context (layered)

1. `.cursorrules` and `.cursor/rules/`
2. `AGENTS.md` (Layer 0)
3. `CONTEXT.md` (Layer 1) — choose `01_spec`, `02_implement`, or `03_verify`
4. That stage’s `stages/*/CONTEXT.md` — load **only** the Layer 3 files it lists
5. Promoted `_config/features/` and `_config/tasks/` for the work item

If a required living document is missing, create it in stage `01_spec` from `_config/templates/` **before** writing production code, then promote into `_config/`.

## 2. Propose changes

- Architectural choice → `_config/adr/ADR-XXX-<slug>.md` first (`_config/templates/adr-template.md`)
- User or module behavior → `_config/features/FEAT-XXX-<slug>.md`
- Implementation work → `_config/tasks/TASK-XXX-<slug>.md` linked to a feature
- Do not contradict Accepted ADRs in `_config/architecture-decisions.md`. To change one, add a new ADR that Deprecates the old decision and wait for human confirmation when impact is large.

Ask **one** clarifying question when the spec is ambiguous. Offer alternatives with pros and cons. Prefer `setup/questionnaire.md` for multi-stage runs.

## 3. Tests (mandatory)

TDD: Red (failing test) → Green (minimal code) → Refactor.

Exceptions: trivial getters/setters only.

- Rust: `cargo test` (and `proptest` for invariants)
- Flutter: `flutter test` when `mobile/` exists
- Coverage: ≥ 80% workspace unit tests; **100%** for `sovereign-crypto`

Do not write production code without tests.

## 4. Document code

Every public function, type, and trait needs `///` (Rust) or `///` (Dart) including examples, errors, and security notes when secrets or identity are involved. Keep the markdown feature doc aligned.

## 5. Security-sensitive code

- Implement primitives only in `crates/sovereign-crypto` (or FFI wrappers that call it)
- CSPRNG and constant-time comparison for secrets
- No PII, keys, seeds, or plaintext messages in logs
- TLS 1.3; fail-secure errors
- UI (Flutter/React) must not reimplement cryptography

Details: `_config/security.md`.

## 6. Checklist before submitting

- [ ] ADR added if the change is architectural
- [ ] Feature and task docs complete under `_config/` (promoted from stage 01)
- [ ] Tests written first and passing
- [ ] `///` on public APIs
- [ ] No secrets in logs or source
- [ ] `CHANGELOG.md` Unreleased line cites `FEAT-XXX` or `TASK-XXX`
- [ ] `python3 scripts/validate_architecture.py` passes
- [ ] `python3 scripts/check_documentation.py` passes
- [ ] Format/lint: `cargo fmt`, `cargo clippy -- -D warnings`, `flutter analyze` when applicable
- [ ] Coverage script in CI: `bash scripts/check_coverage.sh`
- [ ] Stage `03_verify` notes written when doing a full run
