# Beta cohort acquisition runbook (FEAT-062)

**Audience:** human ops / marketing  
**Hard rule:** this repository and agents **never** run live user acquisition. Engineering delivers the pack only.

## Goal

Toward ~1,000 beta identities (roadmap success line). Acquisition execution is **human-owned**.

## Waiver

| Item | Status |
|------|--------|
| Live recruit / invite campaigns / ads | **Waived for engineering Done** → [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) (human beta distribution & acquisition ops; also store upload) |

## Human playbook (do not automate)

1. Publish privacy-aligned invite copy (no phone-number account claims).
2. Prefer waitlist or invite codes issued offline; never store emails in `sovereign-node`.
3. Point testers at TestFlight / Play internal track only after FEAT-061 human upload ([#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)).
4. Collect **no PII** in spreadsheets: use opaque invite IDs and aggregate counts only.
5. Cap messaging: self-host first; hosted beta nodes disclose operator privacy notice.

## Engineering handoff

- Clients: FEAT-051 / 057 / 058 / 060 unlock path
- Capacity plan: `_config/capacity-instrumentation-plan.md`
- Health template: `_config/beta/cohort-health-report-template.md`
- Smoke: `./scripts/cohort_ops_dry_run.sh`
