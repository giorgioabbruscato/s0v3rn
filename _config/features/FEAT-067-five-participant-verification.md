# FEAT-067: Five-participant verification study

**ID:** FEAT-067  
**Status:** Proposed  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Soft gap (agent-blocked)

| Residual | Why | Tracker |
|----------|-----|---------|
| Live n=5 human usability study | Requires recruiting volunteers (human-owned acquisition) | [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) |

**Do not mark Done** until five anonymized completes are recorded. Agent-doable prep: protocol + CI proxy green + promoted FEAT/TASK (this file).

## Problem / User Value

FEAT-045 waived the five-participant usability study for safety-number emoji readability and match/mismatch identification to [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4). CI proxies on a 320×568 viewport are not a substitute for five humans. Closing this gap validates verification UX for beta.

## Behavior

Happy path: five anonymized participants each (1) read all six emoji on a small phone and (2) correctly identify match vs mismatch; outcomes recorded without names/phones/face photos; results posted on #4 and verify-notes; checklist User testing section updated from waived to evidenced; `flutter test` verification proxy remains green.

Edge cases:

- Participant cannot complete → record anonymized fail; recruit replacement until five completes or document residual.
- Only tablets available → note form factor; do not claim small-phone Done without at least one small-phone cohort.

## Architecture

Uses existing verification UI (`mobile/lib/verification/`, FEAT-011/045). No new crypto; no Dart cryptography.

## Public APIs / UI Surfaces

- Verification emoji display and match/mismatch UI
- Study evidence: issues + verify-notes only

## Security and Privacy

- Anonymize participants (P1–P5 labels only).
- No names, phone numbers, emails, or face photos in artifacts or issues.
- Never log private keys, mnemonics, or PINs.

## Configuration, Limits, and TTLs

None beyond study size n=5 completes.

## Testing

- Manual: five-participant usability protocol
- Automated: existing `verification_test.dart` / emoji visibility proxy remains green

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Phase / sprint: `_config/phases/06_IMPLEMENTATION_ROADMAP.md` Task 11.2; `_config/sprints/14_SPRINT_11_TASKS.md`
- Tasks: TASK-067
- Prior: FEAT-045; `_config/verification-qa-checklist.md`
- Tracker: [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)
- Changelog: Unreleased item referencing FEAT-067 (after implement)

## How to Operate / Debug

1. Recruit five volunteers; assign only P1–P5 labels.
2. Run emoji readability + match/mismatch tasks on small phone when possible.
3. Write results to `stages/03_verify/output/verify-notes-feat-067.md` and #4.
4. Never store contact data with study results.
