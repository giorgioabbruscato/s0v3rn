# TASK-103: Align Phase 5 checklist with mobile evidence

**ID:** TASK-103  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** Done  
**Priority:** Low  
**Audit findings:** M-21  
**MASVS:** MASVS-AUTH-2, MASVS-RESILIENCE-1, MASVS-STORAGE-2  
**Owner area:** mobile / docs  

Status values: Proposed | In progress | Done | Cancelled

## Goal

Update Phase 5 client-systems status table so Secure Enclave, Biometric Auth, Screenshot Prevention, Jailbreak Detection, and Auto-Wipe reflect verified mobile evidence (or remain explicitly aspirational) before any L2 production claims.

## Problem summary

Phase 5 marks several controls ✅ while mobile code shows intentional soft gaps and missing platform features. Docs over-claim vs device-lab reality.

## Acceptance Criteria

- [x] `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md` §5.5 matches evidence or marks items open/soft-gap
- [x] Cross-links to FEAT-060 evidence pack and closed FEAT-087 TASKs
- [x] No L2 production claim language left unchecked against open Critical/High TASKs
- [x] CHANGELOG docs note when Done

## Soft gaps (documented, not blocking this TASK)

| Gap | Owner |
|-----|-------|
| Auto-Wipe after N PIN fails | Product-gated ⬜ — not shipped; lockout (TASK-088) covers progressive backoff |
| Device-lab biometric / integrity / screenshot verify | Human soft gaps on FEAT-060 evidence + TASK-092 |
| Store / upload key / external audit | [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)/[#13](https://github.com/giorgioabbruscato/s0v3rn/issues/13)/[#5](https://github.com/giorgioabbruscato/s0v3rn/issues/5)/[#7](https://github.com/giorgioabbruscato/s0v3rn/issues/7) |

## Scope

**In:** Phase 5 + related feature status wording  
**Out:** implementing the controls themselves (owned by other TASKs)

## Dependencies

- Update after or alongside TASK-092, TASK-095, TASK-099 closures where those boxes are flipped

## Files and Crates

- `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md`
- `_config/beta/feat-060-biometric-integrity-evidence.md`
- FEAT-087 task index

## Implementation Notes

1. §5.5 legend: ✅ / 🟡 / ⬜ / ⚠️ / ❌ — Auto-Wipe demoted to ⬜ product-gated.
2. §5.3 key hierarchy aligned to ADR-001 (PIN AEAD root; OS sealed blob; biometric gate optional).
3. Deliverables paths corrected to `crates/` + `sovereign-mobile-ffi`.
4. Explicit “no store-ready L2 claim” until human residuals close.

## Test Plan

- [x] Doc review; `python3 scripts/check_documentation.py`
- [x] `python3 scripts/validate_architecture.py`

## Documentation Updates

- Phase 5; FEAT-087; CHANGELOG; crypto-security Auto-Wipe residual note

## Definition of Done

- [x] Docs aligned
- [x] Feature/task docs complete
- [x] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [x] Architecture/documentation scripts pass
