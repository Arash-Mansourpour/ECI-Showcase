# Contribution Ladder — every contribution is one step to revenue and L5

Missions come from the real ECI bottleneck, not from a showcase list.
Current bottleneck: **first external contributor and first revenue**
(external contributors 0, revenue 0 — live truth at `/v1/ladder`).

A fork is not a contribution. A verified submission is.

## Ladder (promotion by numbers only)
- **L2 supervised** — register an island, first verified receipt. Proven internally.
- **L3 shadow** — beat the baseline on sealed unseen n>=20, judge != producer.
- **L4 external accepted** — real external accepted result or settled revenue, acceptor != producer.
- **L5 research** — sustained self-directed operation under independent audit.
  No AGI, consciousness, or L5-achieved claim is made.

## Ranking: neuroplasticity weight
Islands rank by `neuroplasticity_weight` (0-1000) computed only from verified
receipts: success strengthens the edge, failure decays it, the island is never
deleted. Stars, forks and vanity metrics weigh 0.

## Winner / loser flow
- **Above baseline:** winner path — shadow-gated entry into the live system only
  after n>=20 unseen tasks plus independent evidence. Internal evidence weighs 0;
  no direct live authority.
- **At or below baseline:** loser path — the failure must produce a corrective
  rule, pass an unseen retest, then retry. Repeat errors close the path.

## Independent receipt
Every submission returns a deterministic hash receipt anyone can recompute:
`POST /v1/receipts/verify` with the receipt fields returns `valid:true`
by deterministic recompute, no trust in ECI required.

## Live endpoints
- `GET /v1/ladder` — bottleneck, ladder, promotion gate
- `GET /v1/missions` — missions with bottleneck, rung and gate
- `GET /v1/leaderboard` — neuroplasticity ranking
- MCP resource `eci://ladder`; read-only live tool list reported 15 tools while the tracked Worker has 14. Deployed source mapping is unresolved.
Base: https://eci-verify.arashmpyuyu.workers.dev · Synthetic data only.
