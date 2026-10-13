# PoW difficulty calibration (Sprint 2 Task 2.6)

Stable Layer 3 notes for tuning `sovereign-crypto` / `sovereign-protocol` proof-of-work.

## Formula (Phase 1)

```text
device_factor = device_benchmark / reference_benchmark
raw = BASE_DIFFICULTY (1000) * reputation_factor * trust_factor / device_factor
difficulty = clamp(round(raw), 100, 50000)
```

Implemented by `calculate_pow_difficulty` and consumed by `MessageSender::prepare_stranger_send`.

## Calibration process

1. On first launch, run `benchmark_hashes_per_sec(Duration::from_secs(1))` and store the result as `device_benchmark`.
2. Choose a `reference_benchmark` from a mid-range handset lab profile (document the device model in release notes when measured).
3. Start with `reputation_factor = 1.0` and `trust_factor = 1.0` for known contacts; strangers may use lower trust (higher work).
4. After spam reports (>=5 unique), multiply reputation via `SpamReportBook::difficulty_multiplier` (10×) before calling `calculate_pow_difficulty`, or fold into `reputation_factor`.
5. Verify target UX: stranger first-message PoW completes in roughly 1–2 seconds on the reference device at difficulty ≈1000. If too slow, raise `reference_benchmark` or lower base; if too fast for bots, raise base or reputation.

## Battery / ARM notes (methodology)

- Battery impact and ARM crypto instruction optimization are **ops follow-ups**: measure with OS energy APIs on low-end devices; prefer SHA-256 hardware acceleration when available.
- Do not claim lab numbers here until measured. Unit tests use `MIN_DIFFICULTY` (100) for speed.

## Security

- Challenges are `SHA-256(peer_id || payload)` — never include PII in `peer_id` or cleartext personal data in logged challenges.
- Recipients verify with `PowProtectedEnvelope::verify_pow` before accepting stranger traffic.
