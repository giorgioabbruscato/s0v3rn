# Remaining human waivers and Sprint 11 soft gaps

Sprint 7–10 engineering checklists are **Done**. Sprint 11 agent-doable engineering is **closed** (066/069 Done; 067/068 prep Done + live residuals **waived**).

**Autonomous engineering loop stopped** — FEAT-087 / Sprint 13 **Done** (TASK-087…103). Remaining work is human-owned (table below) or Proposed+waived soft gaps (FEAT-067/068). See [`../sprints/16_MOBILE_MASVS_TASKS.md`](../sprints/16_MOBILE_MASVS_TASKS.md).

Closeout steps for humans: [`human-waiver-closeout-playbook.md`](human-waiver-closeout-playbook.md).  
Sprint 11 checklists: [`../sprints/14_SPRINT_11_TASKS.md`](../sprints/14_SPRINT_11_TASKS.md).

## Human-only (agents must not execute)

| Item | Issue | Notes |
|------|-------|-------|
| External security review engagement / sign-off | [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5), [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) | Pack Done (FEAT-046); findings tracker [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6) |
| Legal counsel GDPR/FADP sign-off | [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) | Pack Done (FEAT-063) |
| Store upload (App Store / Play) | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) | Pack Done (FEAT-061) |
| Play App Signing upload keystore | [#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13) | TASK-089 agent scaffolding Done; secrets never in git |
| Live ~1,000 user acquisition | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) | Runbooks Done (FEAT-062) |
| Sponsor/operator outreach | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) | Materials Done (FEAT-064) |
| Public docs hosting publish | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) | In-repo `docs/` Done (FEAT-065) |

## Sprint 11 soft gaps (waived for engineering close; FEAT Done only with evidence)

| Item | Issue | Specs |
|------|-------|-------|
| Camera lighting QA (live optical residual) | [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) | FEAT/TASK-066 **Done** (CI proxy); live camera rows pending device lab |
| Five-participant verification study | [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) | FEAT/TASK-067 Proposed; checklist **waived** until live n=5 |
| Cover-traffic Energy Log on device | [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) | FEAT/TASK-068 Proposed; checklist **waived** until device Energy Log |
| Tauri WebView / `tauri build` | [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) | FEAT/TASK-069 **Done** (macOS); optional CI WebKit residual |

Do **not** close soft-gap issues until live evidence exists. Human-only issues close only via the playbook.

## Agent follow-on

| Item | Specs |
|------|--------|
| Security-audit remediation | FEAT-078/079 **Done**; FEAT-087 **Done** (TASK-087…103) |
| Mobile MASVS | Sprint 13 closed; device-lab / store / audit residuals human-owned |
