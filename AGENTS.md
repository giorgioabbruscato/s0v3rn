# SovereignChat — Cursor Agent Identity (Layer 0)

Privacy-first, self-hostable messenger (E2EE, anonymous routing, no PII, local-first, AGPLv3, GDPR/Swiss FADP by design).

This workspace uses **ICM** (Interpretable Context Methodology) with a **Cursor-centric** entry. Do not look for `CLAUDE.md`.

## Structure

| Layer | Where | Role |
|-------|--------|------|
| 0 | This file + `.cursorrules` + `.cursor/rules/` | Identity and hard constraints |
| 1 | `CONTEXT.md` | Which stage handles which work |
| 2 | `stages/*/CONTEXT.md` | Stage contract (inputs / process / outputs) |
| 3 | `_config/` | Stable reference (specs, conventions, living FEAT/TASK/ADR) |
| 4 | `stages/*/output/` | Run-specific drafts and notes |

## Navigation

1. `.cursorrules` and `.cursor/rules/` (always on)
2. This file (`AGENTS.md`)
3. `CONTEXT.md` — pick the active stage
4. That stage’s `CONTEXT.md` — load **only** the Layer 3 paths it lists
5. Code under `crates/`, `server/`, `mobile/`, `desktop/`, `web/` when present

**Forbidden:** dumping all of `_config/` into context in one go.

## Stack (when source exists)

- **Crypto / server:** Rust (Tokio, Axum REST, Tonic gRPC, SQLite+SQLCipher)
- **Mobile:** Flutter + Rust FFI (no Dart cryptography)
- **Desktop:** Tauri + Rust
- **Web:** React + WASM, emergency-only, with security warnings
- **Crates:** `sovereign-crypto`, `sovereign-network`, `sovereign-protocol`, `sovereign-storage`, `sovereign-api` (not `core/crypto/`)

## Stages

1. `stages/01_spec` — ADR / FEAT / TASK drafts → promote to `_config/`
2. `stages/02_implement` — TDD + production code
3. `stages/03_verify` — architecture/docs/coverage gates + CHANGELOG

Human review is expected between stages. Stage output is editable.

## Setup

New session or unclear work item: fill `setup/questionnaire.md` first.

## Model

Primary agent: Cursor Agent. Follow project rules in `.cursorrules` and `.cursor/rules/`.
