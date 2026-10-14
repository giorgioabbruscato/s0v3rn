# Device integrity policy (TASK-099 / FEAT-060)

**MASVS:** MASVS-RESILIENCE-1 (optional / secondary control)

## Decision

| Flavor | Dart-define | `unknown` | `compromised` |
|--------|-------------|-----------|---------------|
| **standard** (default release) | `SOVEREIGN_INTEGRITY_POLICY=standard` | Soft-warn + **explicit ack** before unlock | Hard block → `IntegrityFailScreen` |
| **highRisk** | `SOVEREIGN_INTEGRITY_POLICY=highRisk` | **Hard block** (fail closed) | Hard block |
| **lab / CI** | `SOVEREIGN_INTEGRITY_POLICY=lab` | Allowed without ack (fixtures) | Hard block when fixture says so |

Build example:

```bash
flutter build apk --dart-define=SOVEREIGN_INTEGRITY_POLICY=highRisk
```

## Wiring

- Channel: `sovereign.integrity` / method `check`
- Android / iOS: heuristic `IntegrityPlugin` (su paths, test-keys, Cydia paths, …)
- Unlock UX: blocked → fail screen; standard unknown → `IntegrityUnknownScreen`

## Residual risk (accepted)

1. Heuristic jailbreak/root detection is **bypassable** — not a primary E2EE control.
2. No Play Integrity / DeviceCheck / App Attest in this TASK (soft gap / future).
3. PIN → Rust AEAD, sealed storage, pinning, and backup deny remain the real bars.
4. Device-lab rooted emulator confirmation is human (verify-notes).

Do **not** market integrity heuristics as attestation or as a substitute for PIN.
