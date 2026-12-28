# ECI MCP Server — Public Island Federation

Advanced MCP server mirroring the [public API](../API.md). One Rust
binary, zero dependencies, synthetic data only.

- Transports: stdio (`--mcp-stdio`) and HTTP `POST /mcp`.
- Protocol: MCP Streamable HTTP; send `initialize` first with `Accept: application/json, text/event-stream`, then `notifications/initialized`; negotiated version 2025-03-26.
- Tools (17, live v1.10.4): `eci_verify, island_register, island_validate, mission_list, mission_submit, receipt_verify, leaderboard, evolution_log, shadow_packet, migration_packet, migration_submit, receipt_feed, challenge, evolution_network, internet_of_cognition, intelligence_discovery, shadow_return`.
- Resources: `eci://missions`, `eci://leaderboard`, `eci://evolution`.
- Prompts: `join_federation`.
- Guards: sensitive input refused with exact cause, island fingerprint (anti-Sybil strength UNPROVEN: self-asserted, no identity proof), rate limit 60/hour/client, hash-chained receipts,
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
- MCP (streamable HTTP, protocol 2025-03-26 (negotiated; 2024-11-05 also accepted)): POST https://eci-verify.arashmpyuyu.workers.dev/mcp

Verified live 2026-12-26: health 200, MCP initialize + tools/list (17 tools on v1.10.4) + tools/call for every tool 200 (register, validate, submit score 11/20 receipt, receipt_verify deterministic + KV, leaderboard, evolution_log), resources/list and prompts/list 200, sensitive refusal 422. Worker source: [../worker/worker.js](../worker/worker.js), KV-backed registry/receipts, deterministic receipts. Rate limit 60 requests/hour/IP in code; live 429 trigger not yet proven. Audit test island/receipt removed after verification. External islands 1 (Maria/NIXA), revenue 0.

The repository also contains a separate exact-arithmetic v3 implementation in [../verifier/README.md](../verifier/README.md). Its Worker source is not the hosted v1.10.4 endpoint described above.
