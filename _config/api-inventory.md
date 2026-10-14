# REST API inventory (TASK-086 / FEAT-078)

**Authoritative machine inventory:** [`../server/openapi.yaml`](../server/openapi.yaml)  
**Drift gate:** `python3 scripts/check_openapi_routes.py` (compares Axum `.route` registrations to OpenAPI)

## Deployed REST (capability-auth when required)

| Method | Path | Notes |
|--------|------|-------|
| GET | `/health` | Unauthenticated status |
| POST | `/api/v1/messages` | Store; PoW/rates (TASK-082) |
| GET | `/api/v1/messages/by-swarm/{swarm_id}` | **Live** path (not Phase-4 `{swarm_id}` alone) |
| DELETE | `/api/v1/messages/{message_id}` | `deletion_signature` (TASK-080) |
| GET | `/api/v1/prekeys/{sovereign_id}` | |
| POST | `/api/v1/prekeys/upload` | Identity `signature` (TASK-081) |
| GET | `/api/v1/swarm/{sovereign_id}` | |
| POST | `/api/v1/swarm/rotate` | Capability id bind |
| POST | `/api/v1/recovery/vault` | Guardian hash (TASK-079) |
| GET | `/api/v1/recovery/vault/{vault_id}` | `X-Sovereign-Guardian-Token` |
| POST | `/api/v1/devices/push` | Device-signed (TASK-106) |
| DELETE | `/api/v1/devices/push` | Device-signed unregister |
| POST | `/api/v1/dsar/erase` | TASK-105 |
| GET | `/api/v1/dsar/export` | Opaque node-held only |
| POST | `/federation/v1/handshake` | Peer allow-list (TASK-085) |
| POST | `/federation/v1/message/relay` | |
| GET | `/federation/v1/user/lookup` | Unknown → 404 |

## Not shipped (explicit)

| Item | Disposition |
|------|-------------|
| `GET /api/v1/messages/{swarm_id}` | Historical Phase-4 sketch; **superseded** by `by-swarm` — no redirect |
| `GET /user/data`, Art. 20 server JSON, `POST /consent/withdraw` | **Not shipped**; DSAR erase/export + client mnemonic (FEAT-063 / TASK-105); counsel [#8] |
| GraphQL | **None** |
| Webhooks | **None** |
| `crates/sovereign-api` published crate | **Absent** (planned name in overview only; REST lives in `server/`) |

## gRPC

Out of OpenAPI scope. See FEAT-048 / TASK-083 (`NodeService` mTLS).

## Related

- Phase-4 §4.3 notes updated for path drift
- FEAT-078 Done when TASK-086 Done
- Deployment: `_config/deployment.md`
