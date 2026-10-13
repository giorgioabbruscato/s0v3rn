# FEAT-044: Device platform builds (APK and iOS)

**ID:** FEAT-044  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 2 left Platform builds unchecked: `flutter build apk` and `flutter build ios --no-codesign` are not proven in CI or a documented host path. Without reproducible device builds, Mobile Beta (M5) cannot claim installable artifacts.

## Behavior

Happy path: a documented CI job and/or host script runs Android and iOS Flutter builds successfully; results (pass/fail, commit SHA, artifact paths) are recorded in verify-notes; `_config/verification-qa-checklist.md` Platform builds items are checked.

Edge cases:

- Missing Android SDK / Xcode on the runner → fail with clear docs on required toolchain versions; do not fake green.
- Codesign unavailable → iOS uses `--no-codesign` only; signing for store distribution is out of scope.
- Build warnings that do not fail the build → note in verify-notes; blockers stay red.

## Architecture

Flutter app under `mobile/`. No change to Rust crypto crates. Optional CI workflow under `.github/workflows/` (or equivalent) plus host instructions in verify-notes / deployment docs.

## Public APIs / UI Surfaces

None (build/ops surface). Commands:

- `cd mobile && flutter build apk`
- `cd mobile && flutter build ios --no-codesign`

## Security and Privacy

- No secrets in build logs (signing keys, API tokens).
- No PII in verify-notes artifacts.

## Configuration, Limits, and TTLs

Document Flutter/SDK/Xcode versions used. None for TTLs.

## Testing

- CI or documented host run produces successful APK and iOS `--no-codesign` build.
- Checklist Platform builds boxes checked after evidence is filed.

## Related Documents

- ADRs: `_config/architecture-decisions.md` (§1 crate / client layout)
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.1; Phase 5 client systems
- Tasks: TASK-044
- Checklist: `_config/verification-qa-checklist.md` (Platform builds)
- Changelog: Unreleased item referencing FEAT-044 (on implementation)

## How to Operate / Debug

1. Follow verify-notes for toolchain install.
2. Re-run the two Flutter build commands locally.
3. On failure, capture Flutter doctor output (no secrets) into an issue.
