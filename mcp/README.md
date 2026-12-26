# ECI MCP Server: Public Island Federation

MCP server mirroring the [public API](../API.md). Synthetic data only.

- Stdio: `python3 eci_verify_server.py` (Python 3, zero dependencies, in `mcp-server/`).
- Rust transports: stdio (`cd api && cargo run --release -- --mcp-stdio`) and HTTP `POST /mcp` on port 8787.
- Protocol version: `2024-11-05` (honest, as implemented).
- Tools: `eci_verify`, `island_register`, `island_validate`, `mission_list`, `mission_submit`, `receipt_verify`, `leaderboard`, `evolution_log`.
- Resources: `eci://missions`, `eci://leaderboard`, `eci://evolution`.
- Prompts: `join_federation`.
- Guards in the Rust API: sensitive input refused with exact cause, anti-Sybil island fingerprint, rate limit 60/hour/client, hash-chained receipts, sandbox default-deny (answers are data, never executed).

## `eci_verify` v3

Arguments: `claim` (full equation such as `0.1 + 0.2 = 0.3`, or a left expression) and optional `expected` (right side). Returns JSON with `verdict`, `verified`, `canonical_claim`, exact rational `left`, `right`, `difference`, `reason`, `claim_hash`, `receipt` and `synthetic_only: true`.

- `verified_true`: both sides parse and are exactly equal (for example `0.1 + 0.2 = 0.3` gives `3/10` and `3/10`).
- `verified_false`: both sides parse and differ (receipt still records the false result; `verified` is false).
- `invalid_claim`: unparseable or out-of-bounds input, with an exact `reason` (`division_by_zero`, `overflow`, `missing_equals`, `multiple_equals`, `invalid_number`, `unexpected_character`, `syntax_error`, `empty`, `too_long`).
- `sensitive_refused`: credential-like text, emails or 16+ digit runs are refused and not echoed. The stdio Python server marks this as `isError: true` with `error: "sensitive_refused"` and `cause`.

The tool is not a fact checker: it verifies arithmetic claims only.

```bash
cd ../api && cargo run --release -- --mcp-stdio
# {"jsonrpc":"2.0","id":1,"method":"initialize"}
# {"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

Python MCP server tests: `py -X utf8 mcp-server/test_eci_verify_server.py` (runs all 48 conformance vectors plus a stdio JSON-RPC roundtrip).

Registry packet: [../server.json](../server.json), [../glama.json](../glama.json).

## Hosted endpoint status: LEGACY, PENDING REDEPLOY

The previously deployed endpoint at `https://eci-verify.arashmpyuyu.workers.dev` is stale. It was probed on 2026-12-26 and returned `verified:true` for false claims such as `37 + 48 = 86` over both `/verify` and MCP `eci_verify`, and listed only `eci_verify` and `mission_list`. Its `/v1/*` routes returned 404.

A corrected, dependency-free worker source is available at [../verifier/worker.js](../verifier/worker.js) with routes `/health`, `/missions`, `/verify`, `/v1/verify`, `/leaderboard` and `/mcp`, plus CORS and sensitive-input refusal. It passes 48 conformance vectors and HTTP/MCP route tests in Node (`node verifier/test_worker.mjs`). Deployment requires the owner's Cloudflare account credentials, which are not available here, so redeployment has not been performed and no live claim is made.

For an operational public tool today, use the GitHub Pages hub at https://tablotabesh7-del.github.io/hub/, which runs the same v3 exact verifier client-side in the browser.
