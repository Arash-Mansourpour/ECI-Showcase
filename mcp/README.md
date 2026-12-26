# ECI MCP Server — Public Island Federation

Advanced MCP server mirroring the [public API](../API.md). One Rust
binary, zero dependencies, synthetic data only.

- Transports: stdio (`--mcp-stdio`) and HTTP `POST /mcp`.
- Protocol version: `2024-11-05` (honest, as implemented).
- Tools: `eci_verify`, `island_register`, `island_validate`,
  `mission_list`, `mission_submit`, `receipt_verify`, `leaderboard`,
  `evolution_log`.
- Resources: `eci://missions`, `eci://leaderboard`, `eci://evolution`.
- Prompts: `join_federation`.
- Guards: sensitive input refused with exact cause, anti-Sybil island
  fingerprint, rate limit 60/hour/client, hash-chained receipts,
  sandbox default-deny (answers are data, never executed).

```bash
cd ../api && cargo run --release -- --mcp-stdio
# {"jsonrpc":"2.0","id":1,"method":"initialize"}
# {"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

Registry packet: [../server.json](../server.json),
[../glama.json](../glama.json).

## Hosted endpoint — activation packet (not yet live)

No hosted public endpoint is claimed. Exact blocker: no free hosting
account/token is wired for this service yet (Cloudflare Worker free
tier needs the account token via secure entry; GitHub Pages is static
only and cannot run the server). One-step activation once a token is
available: deploy the same binary logic as a Worker/container, set
`PORT`, publish the URL here and in server.json, then verify
`GET /health` + MCP `initialize` live before claiming it.
External users 0, revenue 0 (2026-12-26).
