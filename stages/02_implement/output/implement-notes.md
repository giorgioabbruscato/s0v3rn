# Implementation notes (Sprint 1 continuation)

## Delivered

- ADR-001, FEAT/TASK 003–005 promoted
- `sovereign-crypto`: HKDF master entropy, seal/PIN, BIP-39, Shamir N=5/K=3, guardian AEAD, recovery vault
- `sovereign-storage`: `IdentityKeyStore`, `MemoryIdentityStore`, `OsKeyringStore` (hex password in OS keychain)
- FEAT/TASK-006: recovery + persist integration tests, `<2s` keygen assert, secret non-leakage tests
- FEAT/TASK-007: crate rustdoc lifecycle example, `_config/crypto-security.md`, `_config/ffi-flutter-identity.md`

## Coverage

- `sovereign-crypto`: 100% (tarpaulin `--packages sovereign-crypto`)
- `sovereign-storage`: ≥80% (91.3% measured previously; a few OS keyring error arms remain)

## Open follow-ups

- Flutter iOS Keychain / Android Keystore FFI backends for `IdentityKeyStore` (contract documented; no `mobile/` yet)
- Network guardian protocol / server vault
- Sprint 2 identity verification / anti-spam (new FEAT/TASK required)

## Verify pass (2026-10-13)

- All TASK-001–007 Done; ran `stages/03_verify`
- Architecture + documentation gates clean; coverage script exit 0 (crypto 100%)
- Pre-commit skipped (no `.pre-commit-config.yaml`)
- Notes: `stages/03_verify/output/verify-notes.md`
- Decision: Sprint 1 Week 4 polish ready for human review / PR; no further implement ticks for FEAT-006/007

## Sprint 2 — FEAT-008 / TASK-008 (2026-10-13)

- `SafetyNumber::generate` in `sovereign-crypto` (canonical key order, HMAC-SHA512 key `SovereignChat_v3`)
- Embedded 2048-emoji dictionary (`emoji_dictionary.txt`); workspace `hmac` dependency
- Flutter verification UI (Sprint 2 Task 2.2) still deferred — no `mobile/` stubs

## Sprint 2 — FEAT-009 / TASK-009 (2026-10-13)

- `pow` module: `calculate_pow_difficulty`, `PowChallenge`/`PowSolution` SHA-256 solve+verify, `benchmark_hashes_per_sec`
- Difficulty clamp 100..=50000; BASE=1000 per Phase 1

## Sprint 2 — FEAT-010 / TASK-010 (2026-10-13)

- `antispam`: `StrangerRateLimiter` (50/hour soft limit, progressive delay), `SpamReportBook` (5→10×), `behavioral_fingerprint`

## Sprint 2 — FEAT-011 / TASK-011 (2026-10-13)

- Created real `mobile/` Flutter app (`sovereignchat`)
- `lib/verification/`: SafetyNumberView, StatusChip, QR payload helpers, VerificationScreen, video mockup
- Fixture bridge only (no Dart crypto); `flutter test` green

## Sprint 2 — FEAT-012 / TASK-012 (2026-10-13)

- New crate `sovereign-protocol` with `MessageSender` (rate limit + PoW envelope)
- `_config/pow-calibration.md` for Task 2.6 calibration / battery methodology notes
- `PowSolution::from_nonce` for receive-path verify

## Sprint 2 — FEAT-013 / TASK-013 (2026-10-13)

- Golden vectors from Rust `SafetyNumber` → `mobile/assets/safety_vectors.json`
- `RustVectorVerificationBridge` + E2E Flutter test (both key orders match)
- QA checklist for camera/user study; platform SDKs not present on this agent host

## Sprint 3 — FEAT-014 / TASK-014 (2026-10-13)

- New `sovereign-network` crate: `OnionPacket::build` / `peel` / `peel_bytes`, 4096-byte X25519+AES-GCM layers

## Sprint 3 — FEAT-015 / TASK-015 (2026-10-13)

- `NodeDirectory` DHT-stub lookup, diverse 3-hop selection, reputation floor, route cache, failure eviction

## Sprint 3 — FEAT-016 / TASK-016 (2026-10-13)

- `Swarm::for_user` 7-node hash assignment with 24h epochs; `rs_encode`/`rs_decode` RS(7,4)

## Sprint 3 — FEAT-017 / TASK-017 (2026-10-13)

- `SwarmStore`: RS store on 7 nodes, retrieve ≥4, TTL purge, poll/ack offline queue

## Sprint 3 — FEAT-018 / TASK-018 (2026-10-13)

- `TestNetwork` 10-node harness: onion e2e latency, 3-failure reroute, 1000-message load, RSS helper

## Sprint 3 — FEAT-019 / TASK-019 (2026-10-13)

- `CoverPolicy` / `CoverMode`: Max/Balanced/Power impacts, <20% battery off, wifi_only, 4096-byte cover blobs

## Sprint 4 — FEAT-020 / TASK-020 (2026-10-13)

- `PreKeyBundle::generate` (100 OPK / 3 SPK), replenish, SPK Ed25519 signatures
- `PreKeyDirectory` upload/download/consume_opk in `sovereign-network`
- `Identity::sign` / `verify` / `verify_with_verifying_key`

## Sprint 4 — FEAT-021 / TASK-021 (2026-10-13)

- `x3dh::{initiate,respond}` HKDF-SHA512 root; OPK consume; SPK-only fallback

## Sprint 4 — FEAT-022 / TASK-022 (2026-10-13)

- SPK verify / MITM reject / OPK used counter via PreKeyDirectory

## Sprint 4 — FEAT-023 / TASK-023 (2026-10-13)

- `Session` root/chain KDFs; `seal_session`/`open_session` AES-GCM device-key store

## Sprint 4 — FEAT-024 / TASK-024 (2026-10-13)

- `Session::seal`/`open` AES-256-GCM; skip buffer to MAX_SKIP=1000

## Sprint 4 — FEAT-025 / TASK-025 (2026-10-13)

- `try_resync` / soft skip >100; `SessionFailed` beyond MAX_SKIP

## Sprint 4 — FEAT-026 / TASK-026 (2026-10-13)

- `tests/session_e2e.rs`: <1s setup, 1000 msgs, FS replay fail, PCS continue

## Sprint 4 — FEAT-027 / TASK-027 (2026-10-13)

- `tests/session_security.rs` + `sprint4_audit.md`; soft gap external review

## Sprint 5 — FEAT-028 / TASK-028 (2026-10-13)

- Group::create/rotate_epoch/seal_meta

## Sprint 5 — FEAT-029 / TASK-029 (2026-10-13)

- add_member/remove_member/set_admin

## Sprint 5 — FEAT-030 / TASK-030 (2026-10-13)

- seal_message/open_message

## Sprint 5 — FEAT-031 / TASK-031 (2026-10-13)

- encrypt_file/decrypt_file/progress

## Sprint 5 — FEAT-032 / TASK-032 (2026-10-13)

- erase_medium/erase_large recover helpers

## Sprint 5 — FEAT-033 / TASK-033 (2026-10-13)

- FileTier + IpfsStub

## Sprint 5 — FEAT-034 / TASK-034 (2026-10-13)

- tests/group_e2e.rs

## Sprint 5 — FEAT-035 / TASK-035 (2026-10-13)

- tests/files_e2e.rs

## Sprint 6 — FEAT-036 / TASK-036 (2026-10-13)

- Server binary with TOML/env config and /health

## Sprint 6 — FEAT-037 / TASK-037 (2026-10-13)

- SQLite DB layer with migrations and sealed columns

## Sprint 6 — FEAT-038 / TASK-038 (2026-10-13)

- Message store/retrieve/delete REST endpoints

## Sprint 6 — FEAT-039 / TASK-039 (2026-10-13)

- Pre-key management API with rate limiting

## Sprint 6 — FEAT-040 / TASK-040 (2026-10-13)

- Swarm assignment and rotation API

## Sprint 6 — FEAT-041 / TASK-041 (2026-10-13)

- Recovery vault API with hard 24h TTL

## Sprint 6 — FEAT-042 / TASK-042 (2026-10-13)

- gRPC NodeService with four RPCs

## Sprint 6 — FEAT-043 / TASK-043 (2026-10-13)

- Federation protocol endpoints and Dockerfile

## Sprint 7 — FEAT-044 / TASK-044 (2026-10-14)

- Promoted Sprint 7 FEAT/TASK-044–052 + ADR-002 into `_config/` (044 Status Done; others remain Proposed)
- Host script `scripts/mobile_device_builds.sh` + CI `.github/workflows/mobile-device-builds.yml`
- Host APK PASS with Flutter 3.47.7 + JDK 17 → `mobile/build/app/outputs/flutter-apk/app-release.apk`
- iOS host soft gap (CLT-only / no full Xcode); iOS path documented via macOS CI job `--no-codesign`
- Evidence: `stages/03_verify/output/verify-notes-feat-044.md`
- Checklist Platform builds checked; Task 7.1 boxes closed

## Sprint 7 — FEAT-045 / TASK-045 (2026-10-14)

- `mobile_scanner` live QR path + `QrScanSession` simulate→plugin; permissions Android/iOS
- Checklist Camera/lighting + 5-participant closed with waivers; issues #3 / #4 (no PII)
- `flutter test` green; evidence `stages/03_verify/output/verify-notes-feat-045.md`
- Task 7.2 boxes closed; FEAT/TASK-045 Status Done

## Sprint 7 — FEAT-046 / TASK-046 (2026-10-14)

- Scope pack + engagement runbook under `_config/`; sign-off placeholder under verify output
- Issues #5 (human hire) / #6 (findings tracker); in-sprint hire waived
- Task 7.3 boxes closed; FEAT/TASK-046 Status Done

## Sprint 7 — FEAT-047 / TASK-047 (2026-10-14)

- SQLCipher encrypted `node.db` (`bundled-sqlcipher-vendored-openssl`); wrong-key + migrate tests
- ADR-002 Accepted; client local DB policy stub in `sovereign-storage`
- Task 7.4 boxes closed; FEAT/TASK-047 Status Done

## Sprint 7 — FEAT-048 / TASK-048 (2026-10-14)

- tonic/rustls TLS on gRPC; compose overlay; `grpc::tls_tests` smoke
- deployment.md TLS 1.3 checklist closed; Task 7.5 Done

## Sprint 7 — FEAT-049 / TASK-049 (2026-10-14)

- LiveIpfsClient + IpfsStore; docker-compose.ipfs.yml; skippable live_ipfs test
- Task 7.6 Done; FEAT/TASK-049 Status Done
