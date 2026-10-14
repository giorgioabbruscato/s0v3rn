# Human waiver closeout playbook (Sprint 11 parallel)

Engineering packs for Sprint 7–10 are **Done**. This playbook is for **human owners only**. Agents must not hire counsel, upload to stores, recruit users, or publish production docs hosting.

Track open state in [`human-waivers-remaining.md`](human-waivers-remaining.md). Soft-gap engineering (#3/#4/#10/#12) is Sprint 11 FEAT-066–069 — not this playbook.

## #5 / #7 — External security engagement and marketing sign-off

**Packs ready:** FEAT-046 scope pack; findings tracker [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6).

| Step | Owner action | Done when |
|------|--------------|-----------|
| 1 | Engage external reviewer using `_config/security-review-scope-pack.md` | Engagement recorded on [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) |
| 2 | Receive sign-off **or** findings report | Artifact under `_config/` or `stages/03_verify/output/`; link on #5/#7 |
| 3 | File each finding under [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6) with severity labels | Children linked; Critical/High triaged |
| 4 | Marketing / public-launch claims | Unblocked only after #7 disposition (sign-off or accepted residual risk **for marketing**) |

**Close #5 when:** reviewer engaged and deliverable (sign-off or report) linked.  
**Close #7 when:** M6 marketing gate explicitly accepted or deferred with dated comment.

## #8 — Legal counsel GDPR / FADP sign-off

**Pack ready:** [`_config/legal/gdpr-fadp-review-pack.md`](../legal/gdpr-fadp-review-pack.md) (FEAT-063).

| Step | Owner action | Done when |
|------|--------------|-----------|
| 1 | Send pack to counsel (GDPR + Swiss FADP) | Counsel engagement noted on [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) |
| 2 | Record sign-off or required changes | Written sign-off or change list linked from #8 and pack |
| 3 | If changes required | Open engineering issues; do not claim legal Done until addressed or waived by counsel |

**Close #8 when:** counsel sign-off recorded against the review pack, or explicit defer with owner + date.

## #9 — Store, acquisition, docs host, sponsor outreach

**Packs ready:** FEAT-061 store packaging, FEAT-062 cohort ops, FEAT-064 sponsorship, FEAT-065 in-repo docs.

| Sub-item | Owner action | Done when |
|----------|--------------|-----------|
| Store upload | Execute App Store / Play internal or test track **or** explicit defer | Comment on [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) with track URL or defer rationale |
| Live ~1,000 recruit | Start acquisition per FEAT-062 runbooks **or** explicit defer | Cohort started or defer dated on #9 |
| Docs hosting | Publish external host for `docs/` **or** explicit defer | Public URL or defer on #9 |
| Sponsor outreach | Contact operators using FEAT-064 materials **or** explicit defer | Outreach log (no PII) or defer on #9 |

**Close #9 when:** each sub-item is either executed or explicitly deferred with owner + date. Partial progress may keep #9 open with a checklist comment.

## Agent boundary

| Allowed for agents | Forbidden for agents |
|--------------------|----------------------|
| Update playbook / waiver tracker wording | Live store binary upload |
| Draft issue comment text for humans to post | Hire counsel or security firm |
| Point at packs and runbooks | Live user acquisition / cold outreach |
| Sprint 11 soft-gap engineering (066–069) | Claim marketing or legal Done without human artifact |

## Related

- [`human-waivers-remaining.md`](human-waivers-remaining.md)
- [`../sprints/14_SPRINT_11_TASKS.md`](../sprints/14_SPRINT_11_TASKS.md)
- [`../phases/06_IMPLEMENTATION_ROADMAP.md`](../phases/06_IMPLEMENTATION_ROADMAP.md) Sprint 11
