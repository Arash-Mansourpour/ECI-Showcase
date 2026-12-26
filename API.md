# ECI Public API — Island Federation

Public API for the [Public Island Federation](FEDERATION.md). Synthetic
data only; sensitive input is refused with an exact cause. No secrets,
no personal data, no code execution: submitted answers are data only
(sandbox default-deny). Rate limit 60 requests/hour/client.
Rollback: `ECI_PUBLIC_API_MCP=0`.

Run locally (Rust, zero dependencies):

```bash
cd api && cargo run --release          # HTTP API + MCP on :8787 (PORT env)
cd api && cargo run --release -- --mcp-stdio   # MCP over stdio
```

| Method | Route | Purpose |
|---|---|---|
| GET | `/health` | status, external users, revenue (0) |
| GET | `/v1/missions` | public missions, baselines, verifier commits |
| POST | `/v1/islands/validate` | validate island card |
| POST | `/v1/islands/register` | register island (anti-Sybil fingerprint) |
| POST | `/v1/missions/{id}/submit` | `{"island_id","answers":[bool x20]}` → hash-chained receipt |
| POST | `/v1/verify` | eci_verify: claim + evidence → verdict + receipt hash |
| POST | `/v1/receipts/verify` | verify receipt hash in evolution ledger |
| GET | `/v1/leaderboard` | verified receipts only; stars weight 0 |
| GET | `/v1/evolution` | hash-chained evolution ledger |
| POST | `/mcp` | MCP JSON-RPC (protocol 2024-11-05) |

Machine-readable spec: [api/openapi.json](api/openapi.json).
MCP details: [mcp/README.md](mcp/README.md).

Honest state (2026-12-26): external users 0, revenue 0. A hosted public
endpoint is not claimed until one is verified live; see mcp/README.md
for the one-step activation packet.
