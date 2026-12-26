# ECI Public API: Island Federation

Public API and MCP server for the [Public Island Federation](FEDERATION.md).
Synthetic data only; sensitive input is refused with an exact cause. No secrets,
no personal data, no code execution: submitted answers are data only
(sandbox default-deny). Rate limit 60 requests/hour/client. Rollback:
`ECI_PUBLIC_API_MCP=0`.

Run locally (Rust, zero dependencies):

```bash
cd api && cargo run --release          # HTTP API + MCP on :8787 (PORT env)
cd api && cargo run --release -- --mcp-stdio   # MCP over stdio
```

| Method | Route | Purpose |
|---|---|---|
| GET | `/health` | status, synthetic-only flag, external users 0, revenue 0 |
| GET | `/v1/missions` | public missions, baselines, verifier commits |
| POST | `/v1/islands/validate` | validate island card |
| POST | `/v1/islands/register` | register island (anti-Sybil fingerprint) |
| POST | `/v1/missions/{id}/submit` | `{"island_id","answers":[bool x20]}` returns hash-chained receipt |
| POST | `/v1/verify` | `eci_verify` v3: exact arithmetic claim check, verdict + receipt hash |
| POST | `/v1/receipts/verify` | verify receipt hash in evolution ledger |
| GET | `/v1/leaderboard` | verified receipts only; stars weight 0 |
| GET | `/v1/evolution` | hash-chained evolution ledger |
| POST | `/mcp` | MCP JSON-RPC (protocol 2024-11-05) |

This table describes the checked-in Rust reference API. It is not a verified
contract for the currently deployed Cloudflare Worker. A read-only live check
on 2026-12-26 observed v1.7.0 and 15 MCP tools; `GET /v1/evolution-network`
returned a design packet (`marketplace: false`, 0 external contributors and
0 revenue), and the corresponding MCP tool had no input fields. The tracked
Worker source reports v1.6.0 and does not contain that handler. No live POST
or scoring flow was exercised.

## `POST /v1/verify` (v3)

Request body: `{"claim": "<full equation or left expression>", "expected": "<optional right side>"}`.

- Accepts `+ - * /`, parentheses, unary signs, decimals and ASCII or Persian/Arabic digits.
- Evaluates with exact reduced rationals bounded at `10^15` (overflow fails closed).
- `0.1 + 0.2 = 0.3` returns `verdict: "verified_true"`, `left: "3/10"`, `right: "3/10"`, `difference: "0"`, and a deterministic SHA-256 `receipt`.
- `37 + 48 = 86` returns `verdict: "verified_false"`, `difference: "-1"`.
- Malformed input returns HTTP 200 with `verdict: "invalid_claim"` and an exact `reason` such as `division_by_zero`, `overflow`, `missing_equals`, `syntax_error` or `too_long`.
- Sensitive input (credentials, emails, 16+ digit runs) returns HTTP 422 `sensitive_refused:<cause>` and is not echoed back.
- Response fields: `algo` (`eci-exact-arithmetic-v3`), `verdict`, `verified`, `canonical_claim`, `left`, `right`, `difference`, `reason`, `claim_hash`, `receipt`, `synthetic_only`.

Shared rules and 48 cross-language fixtures: [conformance/](conformance/). Same semantics are implemented by `verifier/eci-verifier.js` (browser/Node/worker), `verifier/worker.js` (Cloudflare Worker source), `mcp-server/eci_verify_server.py` (Python MCP) and `api/src/main.rs`.

Machine-readable spec: [api/openapi.json](api/openapi.json).
MCP details: [mcp/README.md](mcp/README.md).

States (2026-12-26): external users 0, revenue 0. The public browser tool at https://tablotabesh7-del.github.io/hub/ runs v3 client-side. A prior note about the Worker accepting a false arithmetic claim refers to an earlier deployment snapshot; it does not establish current v1.7.0 behavior. The current live `/v1/verify` path was not POST-tested here. Do not rely on its verdict until true/false cases are checked against the current deployment and its exact source release is identified.
