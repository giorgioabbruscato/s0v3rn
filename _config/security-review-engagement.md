# External security review — engagement runbook (FEAT-046)

**Human-owned:** selecting, contracting, and scheduling the reviewer.  
**Agent-delivered:** scope pack + this runbook + artifact paths + tracking issues.

## Goals

1. Share a bounded, secret-free scope pack with an external reviewer.
2. Receive either a **sign-off** or a **findings report**.
3. Triage every finding into a GitHub issue with severity and disposition.
4. Feed M6 (FEAT-052) only after sign-off **or** complete triage with owners.

## Process

### A. Prepare

1. Confirm pack is current: `_config/security-review-scope-pack.md`.
2. Tag a review commit SHA (prefer `main` tip at engagement start).
3. Open or update [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) with NDA/vendor notes (**no secrets in the issue**).

### B. Engage (human)

1. Hire / contract reviewer under NDA if required.
2. Send: scope pack, repo access (or release tarball), this runbook, soft-gap table.
3. Agree deliverable format: short PDF/markdown + severity-ranked findings list.
4. Agree timeline (operational; not a product TTL).

### C. Receive results

1. Store sign-off or findings under:
   - Preferred working path: `stages/03_verify/output/security-review-signoff.md` (replace the placeholder), **or**
   - Promoted summary: `_config/security-review-signoff.md` after maintainer review.
2. Update [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) with link to artifact (path or private URL policy).
3. For each finding: open a child issue; link from [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6).
4. Disposition: **fix** / **accept** / **defer** (owner + follow-up FEAT/TASK). Critical items block related M6 checklist rows until disposition.

### D. Disclosure policy

- Do not publish exploit PoCs or weaponizable detail in public issues before triage allows.
- Never paste production keys, tokens, customer data, or PII into issues or pack updates.

## Waiver (in-sprint)

If no reviewer completes work inside Sprint 7, **Task 7.3 agent deliverables remain Done** when pack + runbook + placeholder + tracking issues exist. Engagement completion is tracked on [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) and gated for M6 via FEAT-052 / Task 7.9.

## Quick links

| Artifact | Path |
|----------|------|
| Scope pack | `_config/security-review-scope-pack.md` |
| Sign-off placeholder | `stages/03_verify/output/security-review-signoff-placeholder.md` |
| Verify notes | `stages/03_verify/output/verify-notes-feat-046.md` |
| Engagement issue | https://github.com/giorgioabbruscato/s0v3rn/issues/5 |
| Findings tracker | https://github.com/giorgioabbruscato/s0v3rn/issues/6 |
