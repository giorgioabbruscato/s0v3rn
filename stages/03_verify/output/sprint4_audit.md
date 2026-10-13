# Sprint 4 security audit notes

**Status:** Automated checks complete; external engineer review is a soft gap.

## Automated

- X3DH tamper fuzz (10k mutations) — reject forged SPK / bad IK
- Ratchet AEAD failure path batch timing sanity
- CryptoError / Debug non-leakage (existing + SessionFailed)
- Tarpaulin `sovereign-crypto` 100%

## Soft gaps (not stop conditions)

- External security engineer review
- Valgrind/ASan full matrix on all targets
- 1M+ iteration long-haul fuzz in CI
