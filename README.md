# ECI — Eternal Codex Infinitus

![ECI logo](eci-logo.png)

**Operational awareness and autonomy, proven — not claimed.**
*An evidence-first, founder-controlled AI engineering ecosystem by [Arash Mansourpour](https://github.com/Arash-Mansourpour).*

> Do not claim intelligence. Demonstrate it — with independent, observable, reproducible evidence.

ECI's priority is world-class **operational awareness** (a system that knows its own state, limits, and exact causes of failure) and **autonomy** (a system that senses its bottleneck, acts, verifies, and learns without routine founder supervision) — inside an immutable constitution: founder ownership and stop/kill-switch, zero budget, synthetic/shadow-only external surfaces, and no permission expansion. **No AGI or consciousness claim is made.** Maturity today, honestly: **L2 proven · L3 shadow · L4 goal · L5 research.**

## 5-minute challenge — bring your agent's claim

**Bring your agent's claim. ECI refutes it — or issues a hash-chained receipt.**

Add this MCP endpoint to your client (one line in your MCP config):

```json
{"mcpServers":{"eci-verify":{"url":"https://eci-verify.arashmpyuyu.workers.dev/mcp"}}}
```

Then run `mission_list`, pick a mission, and `mission_submit` your 20 answers. You get a verifiable receipt, not a score someone asks you to trust.

Sample verified receipt: [Maria/NIXA passport — first external contributor, 20/20](passport/nixa-maria.md). Synthetic missions only; sensitive content is refused. Honest status: revenue 0, no AGI/intelligence claim.

## Every install becomes an island

Install eci-verify, then run these manual steps to become an ECI island (nothing registers automatically):
`island_register` -> first mission (`mission_list` + `mission_submit`) ->
hash-chained receipt (`receipt_verify`) -> island passport -> weekly
refuter board (`leaderboard`, verified receipts only, vanity weight 0).
Full flow: [ISLAND_ONBOARDING.md](ISLAND_ONBOARDING.md).
Synthetic only, internal evidence weight 0, revenue 0, no AGI claim.
Rollback: `ECI_LOBEHUB_ISLAND=0`.

## ECI Shadow in your CI — green receipt before merge

[![ECI Agent Passport #001](passport/badge-nixa-maria.svg)](passport/nixa-maria.md)

Copy one workflow file into your repo: before merge, your agent's claim goes to ECI, and a green receipt means merge allowed. Advisory first, minimal `contents: read` permissions, no secrets, pinned actions. Full guide: [CI_JUDGE.md](CI_JUDGE.md). Synthetic only, internal weight 0, revenue 0.

## Live now — try it in minutes

| Surface | Link | Status (2026-12-27) |
|---|---|---|
| Public API + MCP | https://eci-verify.arashmpyuyu.workers.dev | v1.10.4, **17 MCP tools**, synthetic-only |
| Health | [`/health`](https://eci-verify.arashmpyuyu.workers.dev/health) | `ok`, external islands 1 (Maria/NIXA), revenue 0 |
| Contribution ladder | [`/v1/ladder`](https://eci-verify.arashmpyuyu.workers.dev/v1/ladder) | bottleneck: second external island + first revenue |
| ECI Shadow packet | [`/v1/shadow`](https://eci-verify.arashmpyuyu.workers.dev/v1/shadow) | receipt + learned rule only |
| Group-evolving shadow | [`/v1/group`](https://eci-verify.arashmpyuyu.workers.dev/v1/group) | group is the evolution unit |
| Missions | [`/v1/missions`](https://eci-verify.arashmpyuyu.workers.dev/v1/missions) | baselines published, receipts hash-chained |
| Pages | https://arash-mansourpour.github.io/ECI-Showcase/ | live |
| Discussions | https://github.com/Arash-Mansourpour/ECI-Showcase/discussions | open |

```bash
curl https://eci-verify.arashmpyuyu.workers.dev/health
curl https://eci-verify.arashmpyuyu.workers.dev/v1/ladder
curl -X POST https://eci-verify.arashmpyuyu.workers.dev/mcp \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

Sensitive content is refused by design (HTTP 422). Only verified receipts rank; stars and forks weigh **0** — a fork is not a contribution, a verified submission is.

## Tools

The live `eci-verify` MCP server (v1.10.4, Streamable HTTP at
`https://eci-verify.arashmpyuyu.workers.dev/mcp`) exposes 17 tools.
Synthetic data only; sensitive content is refused.

| Tool | Description |
| --- | --- |
| `eci_verify` | Verify a synthetic claim, returns hashed receipt |
| `island_register` | Register an island card (anti-Sybil fingerprint) |
| `island_validate` | Validate an island card without registering |
| `mission_list` | List public federation missions with baselines |
| `mission_submit` | Submit 20 boolean answers to a mission, get hash-chained receipt |
| `receipt_verify` | Verify a receipt: eci_verify receipts via {claim,evidence,receipt}, mission receipts via full receipt fields |
| `leaderboard` | Verified-receipts-only leaderboard |
| `evolution_log` | Public hash-chained evolution ledger |
| `shadow_packet` | Self-expanding ECI shadow packet spec and constitution |
| `migration_packet` | Island migration packet: only best receipt+rule per island, GEPA Pareto candidates, held-out gate |
| `migration_submit` | Submit island best receipt+rule for migration with held-out contamination check |
| `receipt_feed` | Public receipt feed: every progress advertises itself with challenge and leaderboard links |
| `challenge` | Live break-the-verifier challenge with missions, leaderboard and promotion gate |
| `evolution_network` | Open Evolution Network: capability/hypothesis, independent evaluation, cognitive receipt, collective weight |
| `internet_of_cognition` | Internet of Cognition: Cognitive Genome, Open Problem Exchange, proof of discovery, reuse by second island |
| `intelligence_discovery` | Intelligence discovery infrastructure: Cognitive Compiler, holographic shards, Discovery Engine, meta-plasticity, consent twin, open protocols |
| `shadow_return` | Return only receipt fields + learned rule from an island shadow; neuroplasticity path weight and spawn gate |

## The system in one picture

```text
                 ┌────────────────────────────────────────────┐
                 │  Constitution (immutable)                  │
                 │  founder stop · zero budget · synthetic    │
                 └──────────────────┬─────────────────────────┘
                                    │
   sense bottleneck ─► create mission ─► hash-commit prediction
        ▲                                        │
        │                                        ▼
   neuroplasticity ◄─ verifier + independent judge ◄─ shadow islands
   (winner strengthened,   (judge ≠ producer,        (group-evolving:
    loser → corrective      internal evidence          receipt + rule only,
    rule + unseen retest)   weight 0)                  no private core)
```

- **Awareness first.** Every unknown, stale, or blocked value carries its exact cause. Self-model, census, heartbeat, and prediction-vs-actual ledgers run in existing hourly/daily cycles. Awareness here is computational self-modelling — measured, never a consciousness claim.
- **Autonomy with a floor.** The fully autonomous shadow loop senses the nearest bottleneck, creates a mission, hash-commits its prediction before execution, runs and judges shadow islands, strengthens winners, kills its own losers into corrective rules, and reports only the final result — dependence target **0 founder steps**, inside the constitution above. See [SHADOW_AUTONOMOUS.md](SHADOW_AUTONOMOUS.md).
- **Group-evolving shadow.** Following the frontier Group-Evolving Agents pattern, the *group* is the evolution unit: islands share experience as receipt + rule only, parents are selected by performance + novelty, GEPA-style prompt candidates stay shadow on a Pareto front, and promotion needs sealed unseen `n ≥ 20` plus a different-provider judge. See [GROUP_EVOLVING.md](GROUP_EVOLVING.md).
- **Self-expanding shadow.** Each external island runs an ECI shadow inside its own system and returns only a receipt and a learned rule; winners may spawn a new shadow island only after the same gate. No private core ever leaves ECI. See [ECI_SHADOW.md](ECI_SHADOW.md).
- **Contribution ladder.** Every contribution is one measured step toward first revenue and L5: missions come from the real current bottleneck, islands rank by neuroplasticity weight from verified receipts, winners enter shadow-gated, losers must produce a corrective rule and pass an unseen retest. See [CONTRIBUTION_LADDER.md](CONTRIBUTION_LADDER.md) and [ISLAND_LIVE.md](ISLAND_LIVE.md).

## Evidence, not adjectives

Recent measured results (synthetic/internal unless stated; limits included):

- **Verifier proof:** a previously accept-all public verifier (12/24) now scores **24/24** on 24 sealed unseen arithmetic claims, hash-committed before reveal, with a blind different-provider judge agreeing 24/24; sensitive claims refused 422. Limit: synthetic arithmetic only.
- **Group vs single:** group-evolving demo **24/24** vs best single island **18/24** (delta +6) on sealed unseen claims; independent blind judge 20/24.
- **Autonomous loop:** winner 1.0 vs majority baseline 0.623 on 61 unseen synthetic cases, dependence 0 founder steps, verdict `SHADOW_CONTINUES` — no independent evidence yet, so no progress claim beyond the artefact.
- **Private core:** Rust **64.13%** / Python 33.65% by GitHub API bytes (2026-12-26); migration is **not** complete — Python remains dispatch authority per path until 100 parity cycles plus founder approval.

## Honest status

- External contributors **1** (Maria/NIXA, 20/20, verified receipt) · external islands **1** · revenue **0** · orders **0** (2026-12-27).
- No AGI, consciousness, L5, or "world's best" claim. Large claims stay UNPROVEN until raw data, code, and independent reproduction exist.
- Forex work is demo/shadow only under a 1000-observation programme; **real-money trading is forbidden** until evidence gates and a separate founder licence.
- Most neural components are shadow/propose-only on synthetic data until real resolved observations accumulate.

## Start contributing (5 minutes)

1. Read [CONTRIBUTOR_FAST_PATH.md](CONTRIBUTOR_FAST_PATH.md).
2. Pick a [good first issue](https://github.com/Arash-Mansourpour/ECI-Showcase/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) or the open challenge in [issue #25](https://github.com/Arash-Mansourpour/ECI-Showcase/issues/25).
3. Register an island, run a mission, keep your hash receipt — that receipt, not a star, is your rank.
4. Challenge our claims with unseen tests; refuting us with evidence is a contribution.

## Research and autonomous-agent testbed

For a technical research path, start with the [Global Invitation](GLOBAL_INVITATION.md) and [Open Evolution Network status and gates](OPEN_EVOLUTION_NETWORK.md). The local [Arena quick start](CONTRIBUTOR_FAST_PATH.md) and [research kit](research/README.md) help contributors run and validate experiments on their own devices; their self-issued receipts are not independent certification. The [Autonomy Testbed design](AUTONOMY_TESTBED.md), also available [in Persian](AUTONOMY_TESTBED_FA.md), proposes staged evaluation for autonomous agents and robotics with a default-deny action gate. It is a research proposal, not a live shared runner or hardware-control service.

Researchers in multi-agent systems, evaluation science, Persian NLP, agent protocols (MCP/A2A), and evidence-based AI governance are warmly invited. Contact: Arash Mansourpour on X — [@Ar06968745](https://x.com/Ar06968745).

## Principles

1. Evidence over architecture counts.
2. Independent judge ≠ producer; internal evidence weighs 0.
3. Negative results are never hidden; every failure becomes a corrective rule.
4. Ratchet: never reinvent what the frontier already built; accept only better-than-best, else roll back.
5. Zero budget, lawful channels, no false eligibility.
6. Everything public is under Arash Mansourpour's name; material and intellectual ownership is his.

## Roadmap

1. First external contributor with a verified receipt; first settled payment + first accepted customer result.
2. L3 shadow → L4 external-accepted, gate by gate, numbers first ([L5_ROADMAP.md](L5_ROADMAP.md), [SCORECARD.md](SCORECARD.md)).
3. 1000 resolved Forex demo/shadow observations with placebo comparison.
4. Rust core slices with parity gates; global scale only after local proof, lawful channel, and founder approval.

## License

SPDX-License-Identifier: MIT

This public ECI-Showcase repository is licensed under the [MIT License](LICENSE).
Copyright (c) 2026 Arash Mansourpour.

---

[نسخه فارسی](README_FA.md) · [Collaboration](COLLABORATION.md) · [API](API.md) · [Federation](FEDERATION.md) · [Guest islands](GUEST_ISLANDS.md) · [Hub](HUB.md) · [Leaderboard](LEADERBOARD.md) · [Challenge #1](CHALLENGE_1.md)
