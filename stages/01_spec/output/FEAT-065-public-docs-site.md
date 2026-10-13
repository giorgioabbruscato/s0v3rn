# FEAT-065: Public docs site + self-host quickstart

**ID:** FEAT-065  
**Status:** Done  
**Owners:** SovereignChat maintainers  

## Problem / User Value

Roadmap Task 10.5: public docs (architecture, threat model, self-host) and polished Docker quickstart, linked from launch/store checklists.

## Behavior

In-repo static site under `docs/` serves locally; Docker quickstart polished. External hosting publish is human-waived.

## Architecture

- `docs/index.html` (+ architecture, threat-model, self-host pages)
- `docs/self-host-quickstart.md`
- Links from `_config/m6-launch-readiness-pack.md`, `_config/store/listing-assets-checklist.md`, `_config/deployment.md`
- `scripts/docs_site_dry_run.sh`

## Public APIs / UI Surfaces

Static HTML docs; operator markdown quickstart.

## Security and Privacy

No secrets in docs; local serve only for engineering Done.

## Configuration, Limits, and TTLs

Local `python3 -m http.server -d docs`; compose overlays as documented.

## Testing

- `./scripts/docs_site_dry_run.sh`

## Related Documents

- ADRs: `_config/architecture-decisions.md`
- Tasks: TASK-065
- Human hosting publish: [#9](https://github.com/giorgioabbruscato/s0v3rn/issues/9)
- Roadmap Task 10.5

## How to Operate / Debug

1. `./scripts/docs_site_dry_run.sh`
2. `python3 -m http.server -d docs 8080`
3. Humans publish externally when ready (#9).
