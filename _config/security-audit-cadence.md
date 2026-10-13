# Quarterly security audit cadence (FEAT-055)

**Status:** Process **Done** (engineering). Human calendar booking may remain open via tracking issue.  
**Builds on:** [`security-review-scope-pack.md`](security-review-scope-pack.md), [`security-review-engagement.md`](security-review-engagement.md), FEAT-046.

## Cadence

| Slot | Window (UTC) | Owner | Scope default |
|------|--------------|-------|---------------|
| Q1 | Jan 1 – Mar 31 | Maintainers | FEAT-046 minimum (crypto + server trust + soft-gap inventory) |
| Q2 | Apr 1 – Jun 30 | Maintainers | Preferred: + `sovereign-network` abuse cases |
| Q3 | Jul 1 – Sep 30 | Maintainers | Preferred: + FFI / mobile permission surface |
| Q4 | Oct 1 – Dec 31 | Maintainers | Full preferred pack or burn-down focus |

Each slot: engage → review window ≤ 4 weeks → sign-off **or** findings triage with issues.

## Calendar template (copy into team calendar)

```text
Title: SovereignChat quarterly security review — Q{n} {year}
When: [book 2–4 week engagement window]
Location: async + optional video
Agenda:
  1. Confirm commit SHA / tag under review
  2. Scope confirmation (link security-review-scope-pack.md)
  3. Deliver sign-off OR findings list (severity + issue links)
  4. No secrets/PII in shared artifacts
Attachments: _config/security-review-scope-pack.md, engagement runbook
```

## Findings intake → GitHub issues

1. Create issues under repo `giorgioabbruscato/s0v3rn` (or current origin).  
2. **Labels:** `security` + severity `sev:critical` | `sev:high` | `sev:medium` | `sev:low`.  
3. Body must include: component path, commit SHA, residual risk if deferred, **no secrets**.  
4. Parent tracker optional: reopen/extend [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6) or link FEAT-046 findings parent.  
5. Critical/High block related launch claims until disposition (fix / accept / defer with owner).

## Completeness checklist

- [x] Quarterly slots defined
- [x] Calendar invite template
- [x] Scope pointers to FEAT-046 pack
- [x] Findings → labeled issues path
- [x] Human scheduling residual tracked (issue)

## Explicit out

- App Store / Play upload  
- Cloud production deploy  
- Closing every Medium/Low in the same quarter (Task 8.4 burn-down)
