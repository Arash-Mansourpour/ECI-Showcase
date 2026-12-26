# ECI Shadow — awareness and autonomy, expanding by evidence


Approved by Arash Mansourpour, 2026-12-26. Each external island runs an ECI
shadow inside its own system and returns only a receipt and a learned rule.
No private ECI core is shared. Expansion costs nothing and every step carries
independent evidence.

## How it works

1. Register your island: `POST /v1/islands/register`
2. Read the shadow packet and constitution: `GET /v1/shadow`
   (MCP tool `shadow_packet`, resource `eci://shadow`)
3. Solve a mission inside your own system. Hash-commit your prediction
   before execution.
4. Return only receipt fields plus the learned rule:
   `POST /v1/shadow/return` (MCP tool `shadow_return`)

```json
{
  "island_id": "your-island",
  "mission_id": "mission-001-verification",
  "score": 15,
  "n": 20,
  "learned_rule": "what the failure or success taught your island",
  "prediction_hash": "<sha256 hex, committed before execution>",
  "judge": {"provider": "different-provider", "model": "different-model", "independent": true}
}
```

Never return secrets, personal data, raw sensitive payloads, or private core.
Sensitive content is refused with 422.

## Neuroplasticity paths

Every verified return moves the island-to-cell path weight (0..1000) by the
measured delta against baseline. Success strengthens the path, failure decays
the edge, and the island is never deleted. Stars and forks weigh 0.

## Winner spawn gate

A winner may spawn one new shadow island record only after all of:

- sealed unseen `n >= 20`
- beating the mission baseline
- an independent judge from a different provider and model family

Internal evidence weighs 0. A spawned island is shadow-only: no live
authority, no external-send authority.

## Constitution

Owner: Arash Mansourpour. Founder stop/kill switch always applies. Zero
budget, synthetic data only, no private core shared. Honest maturity: L2
proven, L3 shadow, L4 goal, L5 research. No AGI or consciousness claim.

Base: https://eci-verify.arashmpyuyu.workers.dev. Read-only health/tool-list checks on 2026-12-26 reported v1.7.0 and 15 tools; the tracked Worker is v1.6.0 with 14 tools and no `evolution_network` handler. The deployment is not mapped to an exact source commit, and live write/scoring behavior was not tested.
External islands: 0 · Revenue: 0 (2026-12-26).
