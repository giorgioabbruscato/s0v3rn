# TASK-103: Align Phase 5 checklist with mobile evidence

**ID:** TASK-103  
**Feature:** FEAT-087  
**Sprint:** Post-M5 / mobile L2 hardening  
**Status:** In progress  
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

- [ ] `_config/phases/05_PHASE_5_CLIENT_SYSTEMS.md` §5.5 matches evidence or marks items open/soft-gap
- [ ] Cross-links to FEAT-060 evidence pack and closed FEAT-087 TASKs
- [ ] No L2 production claim language left unchecked against open Critical/High TASKs
- [ ] CHANGELOG docs note when Done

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

Prefer “soft gap / not verified” over false ✅ until device-lab packs exist.

## Test Plan

- Doc review only; `check_documentation.py` if it covers phase refs

## Documentation Updates

- Phase 5; FEAT-087; CHANGELOG

## Definition of Done

- [ ] Docs aligned
- [ ] Feature/task docs complete
- [ ] `CHANGELOG.md` Unreleased lists this TASK or its FEAT
- [ ] Architecture/documentation scripts pass
