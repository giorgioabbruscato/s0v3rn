# Sponsored node operator onboarding checklist

## Before go-live

- [ ] Hardware meets `_config/deployment.md` minimums (or documented smaller lab profile)
- [ ] Generate node keys **offline**; never commit private keys
- [ ] Configure SQLCipher DB key via env/secret mount (FEAT-047)
- [ ] Enable gRPC TLS 1.3 PEMs (FEAT-048)
- [ ] Optional: federation peers + IPFS Kubo on private network
- [ ] Confirm log level does not emit PII / ciphertext bodies
- [ ] Publish operator privacy notice URL (human)
- [ ] Run local smokes: health, TLS, optional federation/IPFS
- [ ] Record opaque node label + region code only (e.g. `eu-central`) — **no** personal email in shared trackers committed to git

## After go-live

- [ ] Watch capacity thresholds (`_config/beta/capacity-watch.md`)
- [ ] Join incident triage channel (human process)
- [ ] Monthly: report aggregates from `success-metrics.md` only

## Support

Use `_config/beta/support-incident-triage.md`. Never request user PINs or recovery phrases.
