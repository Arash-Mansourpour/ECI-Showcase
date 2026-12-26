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

## Hosted endpoint — LIVE

Public endpoint (Cloudflare Workers free plan, synthetic data only):

- API base: https://eci-verify.arashmpyuyu.workers.dev
- Health: https://eci-verify.arashmpyuyu.workers.dev/health
- Missions: https://eci-verify.arashmpyuyu.workers.dev/missions
- Verify: POST https://eci-verify.arashmpyuyu.workers.dev/verify
- MCP (streamable HTTP, protocol 2024-11-05): POST https://eci-verify.arashmpyuyu.workers.dev/mcp

Verified live 2026-12-26: health/missions/verify 200, sensitive refusal 422, MCP initialize/tools-list/tools-call 200. Rate limit 60 requests/hour/IP in code; live trigger not yet proven (edge cache counter). External users 0, revenue 0.
