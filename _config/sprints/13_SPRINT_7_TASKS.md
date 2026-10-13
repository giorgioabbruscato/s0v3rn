# Sprint 7: Soft Gaps + Milestones M5/M6

**Duration:** 4 weeks  
**Phase:** 5–6 (Clients + Deployment readiness)  
**Goal:** Close Sprint 6/production soft gaps and gate roadmap milestones M5 (Mobile Beta) and M6 (Public Launch readiness)

## Soft-gap closure

### Task 7.1: Device builds (FEAT/TASK-044)
- [x] CI or documented host path runs `flutter build apk`
- [x] CI or documented host path runs `flutter build ios --no-codesign`
- [x] Results recorded in verify-notes
- [x] Platform builds section in `_config/verification-qa-checklist.md` checked

**Acceptance Criteria:**
- Android and iOS build commands succeed on the recorded path
- Artifacts/locations cited for M5 (Task 7.8) consumption
- FEAT/TASK-044 promoted and Status Done when complete

**Maps to:** FEAT-044 / TASK-044 (`device-builds`)

### Task 7.2: Verification manual QA (FEAT/TASK-045)
- [x] Wire camera plugin (or document simulate→plugin path)
- [x] Complete Camera/lighting section of verification QA checklist
- [x] Complete 5-participant section of verification QA checklist
- [x] Issues filed for residuals; no PII in study artifacts

**Acceptance Criteria:**
- Checklist sections closed or waived with issue links
- Evidence usable as M5 prerequisite
- FEAT/TASK-045 promoted and Status Done when complete

**Maps to:** FEAT-045 / TASK-045 (`verification-manual-qa`)

### Task 7.3: External security review (FEAT/TASK-046)
- [x] Scope pack (threat model pointer, crates list, known soft gaps)
- [x] Engage external reviewer (process + pack; engagement may be human-owned) — **waived in-sprint**; hire tracked [#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)
- [x] Sign-off artifact under `_config/` or `stages/03_verify/output/` — placeholder + path defined; real sign-off on #5
- [x] Open issues for findings — tracker [#6](https://github.com/giorgioabbruscato/s0v3rn/issues/6)

**Acceptance Criteria:**
- Sign-off received **or** findings triage complete with owners
- Pack and artifact paths recorded for M6 (Task 7.9)
- FEAT/TASK-046 promoted and Status Done when complete

**Maps to:** FEAT-046 / TASK-046 (`external-security-review`)

### Task 7.4: Native SQLCipher (FEAT/TASK-047)
- [x] Server (and client local DB path in Phase 5) use SQLCipher (or equivalent native encrypted SQLite)
- [x] Migration from AEAD-column soft-gap pattern
- [x] Tests green
- [x] ADR for native SQLCipher Accepted/promoted

**Acceptance Criteria:**
- Encrypted SQLite story matches ADR; AEAD-column workaround no longer the launch claim
- FEAT/TASK-047 promoted and Status Done when complete

**Maps to:** FEAT-047 / TASK-047 (`native-sqlcipher`)

### Task 7.5: gRPC TLS 1.3 (FEAT/TASK-048)
- [x] Document TLS 1.3 termination for gRPC `:8444` (sidecar or tonic TLS)
- [x] Ship termination path in deployable config/compose
- [x] `_config/deployment.md` TLS checklist item closed
- [x] Smoke test recorded

**Acceptance Criteria:**
- TLS 1.3 enforced on production gRPC path
- FEAT/TASK-048 promoted and Status Done when complete

**Maps to:** FEAT-048 / TASK-048 (`grpc-tls13`)

### Task 7.6: Live IPFS (FEAT/TASK-049)
- [x] Replace IPFS stub CID path with configurable live Kubo/HTTP API peer
- [x] Large-tier upload/fetch integration test against local daemon or documented compose service
- [x] No PII in IPFS-related logs

**Acceptance Criteria:**
- Live peer configurable; integration evidence linked
- FEAT/TASK-049 promoted and Status Done when complete

**Maps to:** FEAT-049 / TASK-049 (`live-ipfs`)

### Task 7.7: Live federation (FEAT/TASK-050)
- [x] Multi-node federation handshake/relay/lookup against ≥2 live `sovereign-node` instances (compose)
- [x] TLS-aware federation path
- [x] No PII logs

**Acceptance Criteria:**
- Compose (or equivalent) demo passes handshake, relay, and lookup
- FEAT/TASK-050 promoted and Status Done when complete

**Maps to:** FEAT-050 / TASK-050 (`live-federation`)

## Milestone gates

### Task 7.8: Mobile beta M5 (FEAT/TASK-051)
- [x] Prerequisites: Task 7.1 (044) and Task 7.2 (045) Done or waived with issues
- [x] `mobile/` installs on Android + iOS (device or device farm)
- [x] IdentityKeystore mobile wiring (iOS Keychain / Android Keystore via FFI, ADR-001)
- [x] Verification UI usable on device; core 1:1 chat smoke against test node
- [x] Roadmap M5 criteria: iOS + Android testable

**Acceptance Criteria:**
```
044–045 → 051
IdentityKeyStore mobile backends persist sealed identity across restart
Chat smoke + verification on real/device-farm installs
Desktop/web explicitly Out for M5
```

**Maps to:** FEAT-051 / TASK-051 (`mobile-beta-m5`)  
**Layer 3:** `_config/features/FEAT-051-mobile-beta-m5.md`, `_config/tasks/TASK-051-mobile-beta-m5.md`

### Task 7.9: Public launch readiness M6 (FEAT/TASK-052)
- [x] Prerequisites: Tasks 7.3–7.7 (046–050) and Task 7.8 (051) Done or triage/waived with issues
- [x] Security sign-off or findings triage complete
- [x] SQLCipher + TLS + live IPFS + live federation demonstrated
- [x] Docker self-host path + GDPR/ops docs
- [x] Capacity and instrumentation plan toward roadmap ~1,000 beta users
- [x] Launch checklist complete (this section)

**Acceptance Criteria:**
```
046–050 + 051 → 052
In: capacity/instrumentation plan; deployment + GDPR/ops readiness
Out: acquiring 1,000 real users (ops/marketing)
```

**Maps to:** FEAT-052 / TASK-052 (`public-launch-m6`)  
**Layer 3:** `_config/features/FEAT-052-public-launch-m6.md`, `_config/tasks/TASK-052-public-launch-m6.md`

## Dependency graph

```
7.1 (044) ──┐
            ├──► 7.8 (051 M5) ──┐
7.2 (045) ──┘                   │
7.3 (046) ──┐                   │
7.4 (047) ──┤                   ├──► 7.9 (052 M6)
7.5 (048) ──┤                   │
7.6 (049) ──┤                   │
7.7 (050) ──┘───────────────────┘
```

## Deliverables

| Item | Location | Format |
|------|----------|--------|
| FEAT/TASK-044–052 | `_config/features/`, `_config/tasks/` | Markdown |
| SQLCipher ADR | `_config/adr/ADR-002-native-sqlcipher.md` | Markdown |
| Device build evidence | `stages/03_verify/output/` / verify-notes | Notes |
| Security review pack/sign-off | `_config/` or `stages/03_verify/output/` | Artifact |
| Deployment TLS / Docker | `_config/deployment.md`, `server/` | Docs + compose |
| Capacity/instrumentation plan | Linked from FEAT-052 | Markdown |
| This sprint checklist | `_config/sprints/13_SPRINT_7_TASKS.md` | Markdown |

## Definition of Done

- [x] Tasks 7.1–7.7 soft gaps closed (or explicitly waived with issues)
- [x] Task 7.8 M5 mobile beta accepted
- [x] Task 7.9 M6 launch *readiness* accepted (not “1,000 users acquired”)
- [x] FEAT/TASK-044–052 promoted; Status values accurate
- [x] Architecture + documentation gates pass where code/docs changed
- [x] Demo: installable mobile beta + self-hosted TLS/federated node path

**Sprint 7 closed.** Next: Sprint 8 / [FEAT-053](../features/FEAT-053-network-load-harness.md) (Roadmap Task 8.1). Human-owned residuals: [#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7), [#8](https://github.com/giorgioabbruscato/s0v3rn/issues/8), [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9).

## Blockers

- External auditor engagement may be human-owned (Task 7.3 delivers pack + process)
- Apple codesign / device farm access for iOS acceptance beyond `--no-codesign`
- FEAT/TASK-044–050 drafts must land and pass review before M5/M6 can close
- Native SQLCipher ADR must be Accepted before claiming storage soft gap closed

## Dependencies

- Sprint 6 server/API completion (FEAT/TASK-036–043) and documented soft gaps
- Flutter `mobile/` tree and FFI contract (`_config/ffi-flutter-identity.md`, ADR-001)
- Phase docs: `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`, `_config/phases/06_IMPLEMENTATION_ROADMAP.md`
- Optional: device farm / signing credentials for store-like installs
