# Implement notes — TASK-104 / FEAT-079

- `server/src/config.rs`: `node.lab` / `SOVEREIGN_LAB`; refuse `LAB_SAMPLE_DB_KEY_HEX` + `LAB_FEDERATION_DB_KEY_HEX` when `!lab`
- `server/config/default.toml`: `lab = true` + LAB ONLY comments
- `.gitignore`: `.env` / `.env.*` with example exceptions
- Compose federation/grpc-tls: `SOVEREIGN_LAB=true` + LAB ONLY banner; ipfs compose banner only
- Smoke scripts: `lab = true` in temp TOML
- Docs: `_config/deployment.md`, sprint index, roadmap Sprint 12
