# Sprint 11: Soft-gap closeout + launch ops residuals

**Duration:** 4 weeks  
**Phase:** Post-M6  
**Goal:** Close device-lab / host soft gaps deferred from Sprint 7–10 (#3/#4/#10/#12); run human waiver closeout in parallel (#5/#7/#8/#9)

## Soft-gap closure

### Task 11.1: Camera lighting QA (FEAT/TASK-066) — **Done**
- [x] Complete bright indoor lighting row — CI proxy PASS; live optical soft gap [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
- [x] Complete dim light row — CI proxy + device methodology; live soft gap [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
- [x] Complete glare / outdoor sun row — CI proxy + device methodology; live soft gap [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3)
- [x] Target: successful QR decode in under 3 seconds under good lighting (CI proxy asserts)
- [x] Anonymized evidence in `stages/03_verify/output/`; update `_config/verification-qa-checklist.md`
- [x] Update [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3) — comment template in `camera-lighting-qa.md` (live residual remains until device lab)

**Acceptance Criteria:**
- Checklist Camera/lighting section closed with CI proxy evidence + device methodology (live optical soft gap [#3](https://github.com/giorgioabbruscato/s0v3rn/issues/3); FEAT-054 pattern)
- No PII (no face photos, names, or device serials tied to people)
- FEAT/TASK-066 promoted and Status Done

**Maps to:** FEAT-066 / TASK-066 (`camera-lighting-qa`)

### Task 11.2: Five-participant verification study (FEAT/TASK-067) — **waived (human soft gap)**
- [x] Protocol + CI proxy (`verification_test.dart`) green; FEAT/TASK-067 promoted (Status Proposed until live n=5)
- [x] Checklist User testing rows closed with CI proxy + **waiver** [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)
- [x] Live five anonymized participants — **waived in-sprint**; human-owned study tracked [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)
- [x] Match/mismatch live cohort — **waived in-sprint**; same [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)
- [x] Results / close [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4) — deferred to human closeout (do not mark FEAT Done until evidence)

**Acceptance Criteria:**
- Agent-doable prep Done (protocol + proxy + promote); live study remains human-owned on [#4](https://github.com/giorgioabbruscato/s0v3rn/issues/4)
- No names, phones, or face photos in artifacts
- FEAT/TASK-067 Status Done only when live n=5 evidence lands (not this waiver)

**Maps to:** FEAT-067 / TASK-067 (`five-participant-verification`)

### Task 11.3: Cover-traffic Energy Log on device (FEAT/TASK-068) — **waived (device soft gap)**
- [x] Synthetic harness + methodology in `cover-battery-profile.md`; FEAT/TASK-068 promoted (Status Proposed until device rows)
- [x] Device result template / host-CI path documented
- [x] Android `batterystats` live run — **waived in-sprint**; device/farm tracked [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10)
- [x] iOS Energy Log live run — **waived in-sprint**; same [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10)
- [x] Confirm/adjust `CoverPolicy::beta_default()` from device evidence — deferred until [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10); synthetic default stands
- [x] Close [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10) — deferred to device lab (do not mark FEAT Done until evidence)

**Acceptance Criteria:**
- Agent-doable prep Done (methodology + synthetic + promote); live Energy Log remains device soft gap on [#10](https://github.com/giorgioabbruscato/s0v3rn/issues/10)
- Synthetic harness still green; no PII in artifacts
- FEAT/TASK-068 Status Done only when device rows land (not this waiver)

**Maps to:** FEAT-068 / TASK-068 (`cover-energy-log`)

### Task 11.4: Tauri WebView / `tauri build` (FEAT/TASK-069) — **Done**
- [x] Host documents and runs `tauri build --debug` / GUI path (`./scripts/tauri_build.sh`; macOS)
- [x] Identity + 1:1 chat via WebView IPC (`wave_a::Shell` Double Ratchet) + optional local-node command
- [x] `cargo test -p sovereign-desktop` and Rust smoke remain green without WebKit
- [x] Update `desktop/README.md` with recorded host/CI path
- [x] Update [#12](https://github.com/giorgioabbruscato/s0v3rn/issues/12) (Done + optional CI WebKit residual)

**Acceptance Criteria:**
- Soft gap #12 closed with reproducible build evidence (macOS); optional CI matrix residual
- Headless CI path (Rust smoke) unchanged as fallback
- FEAT/TASK-069 promoted and Status Done

**Maps to:** FEAT-069 / TASK-069 (`tauri-webview-build`)

## Parallel: Human waiver closeout (non-engineering)

Not FEAT-scoped. Owners follow [`_config/beta/human-waiver-closeout-playbook.md`](../beta/human-waiver-closeout-playbook.md).

| Issue | Topic |
|-------|-------|
| [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5) / [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) | External security engagement / M6 marketing sign-off |
| [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8) | Legal counsel GDPR/FADP sign-off |
| [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9) | Store upload, live recruit, docs host, sponsor outreach |

Agents must not perform live store upload, counsel hire, or user acquisition.

## Dependencies

```text
Sprint 7–10 Done (FEAT-045/054/057 packs + waivers)
        │
        ├── 11.1 (066) camera lighting ──┐
        ├── 11.2 (067) 5-participant ────┤── device lab
        ├── 11.3 (068) Energy Log ───────┘
        └── 11.4 (069) Tauri WebView ────── host / CI WebKit
        └── human playbook (#5/#7/#8/#9) ── parallel, non-blocking for 11.x Done
```

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| FEAT/TASK-066–069 | `stages/01_spec/output/` then `_config/features/`, `_config/tasks/` | Markdown |
| Device lab evidence | `stages/03_verify/output/` | Notes |
| Human closeout playbook | `_config/beta/human-waiver-closeout-playbook.md` | Markdown |
| This sprint checklist | `_config/sprints/14_SPRINT_11_TASKS.md` | Markdown |
| Roadmap Sprint 11 | `_config/phases/06_IMPLEMENTATION_ROADMAP.md` | Markdown |

## Definition of Done

- [x] Tasks 11.1 + 11.4 closed (066/069); 11.2–11.3 re-waived soft gaps with protocols + issue links (#4/#10)
- [x] FEAT/TASK-066–069 promoted; Status accurate (067/068 Proposed; 066/069 Done)
- [x] Architecture + documentation gates pass where code/docs changed
- [x] Human playbook items tracked separately (do not block engineering Done)

## Blockers

- Physical Android/iOS devices or farm for 11.2–11.3 (and live optical residual on 11.1 / #3)
- Optional CI WebKit matrix (11.4 Done on macOS host; Linux CI residual #12)
- Human-owned #5/#7/#8/#9 do not block Sprint 11 engineering Done

## Dependencies

- FEAT-045 verification QA (plugin wired; lighting/study waived → #3/#4)
- FEAT-054 cover battery synthetic report + methodology
- FEAT-057 desktop Rust smoke; FEAT-069 closes WebView soft gap #12 (macOS)
- Phase/roadmap: `_config/phases/06_IMPLEMENTATION_ROADMAP.md`
