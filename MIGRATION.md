# Island Migration — separate islands, periodic migration

Operational awareness and autonomy first. Each island is an isolated
sub-population that group-evolves on its own; periodically **only the best
receipt + learned rule** migrates between islands. No raw experience, no
private core, no personal data ever migrates.

## How it works

1. **Isolation** — every island group-evolves separately (GEA pattern:
   the group is the unit of evolution, experience shared inside the island
   as receipt + rule only).
2. **Periodic migration** — per evolution cycle, each island's best entry
   (selection `0.7*performance + 0.3*novelty`) forms the migration packet:
   `receipt_hash`, `learned_rule`, `performance`, `novelty`,
   `held_out_commit_hash`. Nothing else moves.
3. **GEPA cheap prompt evolution** — prompt candidates evolve on a Pareto
   front (accuracy / exact cause / auditability / migration safety) before
   any code-level mutation. Shadow only.
4. **Held-out anti-gaming gate** — held-out set is hash-committed before
   scoring; `train_hashes ∩ held_out_hashes` must be 0. Any overlap blocks
   promotion with `422 held_out_contamination`. Promotion still needs
   unseen `n>=20` + a different-provider judge; internal evidence weight 0.

## Live API / MCP (v1.5.0, 12 tools)

- `GET /v1/migration` — pattern, GEPA candidates, held-out gate, current
  migration packet (best per island).
- `POST /v1/migration/submit` — submit best receipt + rule with
  `train_hashes` / `held_out_hashes`; contamination is rejected.
- MCP tools `migration_packet`, `migration_submit`; resource
  `eci://migration`.
- Base: https://eci-verify.arashmpyuyu.workers.dev

## Synthetic demo (internal, evidence weight 0)

4 specialist islands, sealed held-out 24 claims, contamination overlap 0:
best single island without migration **15/24**, with periodic migration
of best receipt + rule **24/24**, delta **+9**.

## Truth

External islands 0, external contributors 0, revenue 0. L2 proven,
L3 shadow, L4 goal, L5 research. No AGI or consciousness claim.
Owner: Arash Mansourpour. Founder stop always applies.
