# FEAT-046: External security review engagement pack

**ID:** FEAT-046  
**Status:** Done  
**Owners:** SovereignChat maintainers  

Status values: Proposed | In progress | Done | Deprecated

## Problem / User Value

Sprint 4 noted the absence of external security engineer sign-off as a soft gap. Public launch (M6) needs a scoped review pack, an engagement process, and a place for sign-off or findings triage—not an unbounded “audit everything” promise inside one coding sprint.

## Behavior

Happy path: maintainers assemble a scope pack (threat model pointer, crates list, known soft gaps / residual risks), engage an external reviewer (human-owned hiring may complete asynchronously), receive a sign-off artifact or findings report under `_config/` or `stages/03_verify/output/`, and open tracked issues for each finding.

Edge cases:

- Reviewer unavailable in-sprint → pack + process still Done; engagement status noted; M6 gate tracks sign-off separately if needed.
- Critical finding → block related launch checklist items until triage disposition (fix / accept / defer with issue).

## Architecture

Documentation and process only for pack assembly. No mandatory crypto algorithm changes in this FEAT; findings may spawn follow-up FEATs. Crates in scope typically: `sovereign-crypto`, `sovereign-network`, `sovereign-protocol`, `sovereign-storage`, `sovereign-api`, `server/`, mobile FFI boundary.

## Public APIs / UI Surfaces

None. Deliverables:

- Scope pack markdown
- Sign-off or findings artifact path
- GitHub issues for findings

## Security and Privacy

- Scope pack must not include production secrets, private keys, or PII.
- Findings handling: no public disclosure of exploit detail before fix/triage policy.

## Configuration, Limits, and TTLs

None. Engagement timeline is operational, not a product TTL.

## Testing

- Pack completeness checklist (threat model link, crate inventory, soft-gap list, contact path)
- Issues exist for each finding after review returns

## Related Documents

- ADRs: `_config/architecture-decisions.md`; `_config/security.md`
- Scope pack: `_config/security-review-scope-pack.md`
- Engagement: `_config/security-review-engagement.md`
- Sign-off placeholder: `stages/03_verify/output/security-review-signoff-placeholder.md`
- Issues: [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) (engage), [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6) (findings)
- Phase / sprint: `_config/sprints/13_SPRINT_7_TASKS.md` Task 7.3
- Tasks: TASK-046
- Changelog: Unreleased item referencing FEAT-046 (on pack delivery)

## How to Operate / Debug

1. Share scope pack with reviewer under NDA as appropriate.
2. Store sign-off/findings in agreed path; link from sprint checklist.
3. Triage findings into issues with severity labels.
