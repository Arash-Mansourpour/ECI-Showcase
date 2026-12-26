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

## Hosted endpoint status: read-only observation

Read-only checks on 2026-12-26 found `https://eci-verify.arashmpyuyu.workers.dev/health` and MCP `tools/list` reporting v1.7.0 and 15 tools. `/v1/missions` listed three synthetic missions; `/v1/leaderboard` had no rows; health reported 0 external users and 0 revenue. `GET /v1/evolution-network` returned a design packet, and the corresponding MCP tool had an empty input schema.

The checked-in [Worker source](../worker/worker.js) declares v1.6.0 and 14 tools and does not contain the `evolution_network` handler. The deployed response is not pinned to an exact source commit. No live POST, mission submission, or current `/v1/verify` claim was tested. A prior note about false acceptance applied to an earlier deployment snapshot; it does not establish current behavior. Verify current true/false cases and source identity before relying on live verdicts.

The separate v3 exact-arithmetic Worker source is available at [../verifier/worker.js](../verifier/worker.js). It passes 48 conformance vectors and HTTP/MCP route tests in Node (`node verifier/test_worker.mjs`); those tests cover the source, not the current live deployment. The GitHub Pages hub at https://tablotabesh7-del.github.io/hub/ runs the exact-arithmetic verifier client-side in the browser.
