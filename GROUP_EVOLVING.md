# Group-Evolving ECI Shadow

Frontier pattern (Group-Evolving Agents): the group is the evolution unit,
not a single island. Islands share experience as receipt + rule only.
No raw data, no private core.

Read-only live health/tool-list check on 2026-12-26: v1.7.0/15 tools.
Tracked Worker is v1.6.0/14 tools and lacks the `evolution_network` handler;
the deployed commit and live group write flow are not verified.

- `GET /v1/group` — pattern, parent selection, reflection directives,
  GEPA shadow candidates, archive, promotion gate
- `GET /v1/group/pool` — shared experience pool (receipt + rule only)
- `POST /v1/group/experience` — share `{island_id, rule, receipt_hash,
  performance, novelty}`; sensitive data refused (422)
- MCP resource `eci://group`

Parent selection score: `0.7*performance + 0.3*novelty`.
Reflection directives come from the whole shared pool, not own history only.
GEPA-style prompt candidates stay shadow on a Pareto front; any candidate
best on one axis survives. Archive keeps every candidate; losers decay,
never deleted.

Promotion gate: sealed unseen n>=20 + different-provider judge.
Internal evidence weight 0. Winner stays shadow until the gate passes;
never direct live authority.

Project-reported synthetic demo (2026-12-26; not independently reproduced in
this update): 24 sealed unseen arithmetic claims,
hash-committed before reveal. Best single island 18/24, group pooled
24/24, delta +6. Different-provider judge (OVH Qwen, blind) 20/24.
Synthetic only; this is not an AGI or L5 claim.

External islands: 0. Revenue: 0.
