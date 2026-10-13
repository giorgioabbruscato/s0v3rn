# Sponsorship success metrics (no PII)

## Allowed metrics

| Metric | Definition |
|--------|------------|
| Sponsored nodes up | Count of nodes with successful `/health` in period |
| Uptime ratio | Aggregate uptime % across sponsored nodes |
| Region spread | Count of distinct region codes (e.g. `eu`, `ch`, `na`) — not lat/long |
| Federation peers configured | Count (not peer sovereign IDs in public reports) |
| Incident S1/S2 | Counts only |
| Bandwidth class | Bucketed (e.g. &lt;100GB / 100–500 / &gt;500) — no customer IDs |

## Forbidden

Operator names, emails, phone numbers, home addresses, wallet doxxing, end-user identities, message content.

## Reporting cadence

Monthly aggregate table in ops notes (not necessarily committed). Optional anonymized summary may land under `stages/03_verify/output/` without PII.
