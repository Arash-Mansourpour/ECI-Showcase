# ECI — Global Intelligence Discovery Infrastructure (light)

Approved by Arash Mansourpour, 2026-12-26. Built on the existing
Shadow/Showcase/API. No marketplace before the first external contributor.
Private core stays private; external contributors and revenue are still 0.
No AGI or consciousness claim.

## Cognitive Compiler
Developer states goal + constraints + success criteria. ECI searches,
combines and evaluates reasoning, memory, planning, learning, compute and
validation capabilities into a validated specialised system. Validation
requires unseen n>=20, an independent judge (different provider and model,
or a distinct human), positive baseline delta and reproducibility.
Internal evidence weight is 0; a drop means rollback.

## Holographic neural shards
Each node holds a bounded local capability shard with local learning and
distributed memory. Only validated knowledge propagates, with an evidence
hash. The network tolerates node loss, depends on no single model or
server, keeps the private core independent, and never replicates without
bounds.

## Discovery Engine
Anomaly detection, falsifiable hypotheses, experiments, candidate laws,
measured generalisation, and negative results recorded — not hidden.

## Meta-Plasticity (engineering levels, not consciousness)
L1 learn from data · L2 learn from experience · L3 optimise the learning
method · L4 repair cognitive structure · L5 discover and validate new
cognitive architectures. Promotion only with measured improvement.

## Developer cognitive twin
Consent only, portable across models, personal data under the developer's
control. No consent means no learning and no export (refused with 422).

## Value credit
Novelty, utility, reproducibility, efficiency, adoption, durability.
Vanity (stars, forks, views) weight is exactly 0.

## Open protocols (versioned)
- `eci-capability` 1.0.0 — id, kind, tags, cost, quality, validity, shard, provenance
- `eci-evidence` 1.0.0 — unseen n, score, baseline, judge/producer identity, reproducibility, receipt hash
- `eci-memory` 1.0.0 — episodic, validated only, evidence hash, shard, consent
- `eci-learning` 1.0.0 — level L1–L5, improvement, unseen n, independence, rollback

Independent projects can implement these without the private core.
Full schemas: `GET /v1/discovery/protocols`.

## Live API / MCP (v1.9.0, 17 tools)
- `GET https://eci-verify.arashmpyuyu.workers.dev/v1/discovery`
- `GET https://eci-verify.arashmpyuyu.workers.dev/v1/discovery/protocols`
- `POST https://eci-verify.arashmpyuyu.workers.dev/v1/discovery/compile`
- MCP tool `intelligence_discovery` at `https://eci-verify.arashmpyuyu.workers.dev/mcp`

Synthetic labelled live cycle: unseen 200, delta +270 milli, independent
judge, weight 500→568, verdict `validated`, node-loss survives, discovery
negative result recorded, value credit 833, twin privacy and sensitive
data refused 422. Rollback: `ECI_INTELLIGENCE_DISCOVERY=0`.
