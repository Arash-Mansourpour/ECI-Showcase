# ECI path to general-purpose agents and consciousness research

Status: 2026-12-26. This is a project-specific engineering roadmap, not a scientific certification or a claim that the system is conscious.

## Current evidence and project-reported status

This repository's public loop is deterministic, structured and synthetic: five fixed policies run 40 authored tasks in eight categories. The reference policy matches all 40 labels because the task suite, policy and labels were designed together. That is regression conformance by construction, not a held-out evaluation or evidence of general intelligence. It has no language model, open-world perception, online learning, persistent agent memory or real-world side effects. Its hash chain detects edits to a trace when checked against its content; it is not a signature or proof that a claim about the world is true.

The latest main-branch [L5 roadmap](L5_ROADMAP.md) labels ECI's supervised L2 gate as proven, L3 as shadow, L4 as a goal with zero accepted external results, and L5 as research. The [scorecard](SCORECARD.md) reports a sealed 24-claim result of 24/24 against an always-accept baseline at 12/24, with 24/24 agreement from an OVH Qwen judge. This change did not reproduce or inspect the sealed cases, raw receipts, or judge process; treat those numbers as project-reported evidence, not independent verification.

Read-only checks on 2026-12-26 found the live [health endpoint](https://eci-verify.arashmpyuyu.workers.dev/health) and MCP tool list reporting v1.7.0 and 15 tools; [missions](https://eci-verify.arashmpyuyu.workers.dev/v1/missions) listed three synthetic missions and the [leaderboard](https://eci-verify.arashmpyuyu.workers.dev/v1/leaderboard) had no rows. Health reported zero external users and revenue. `GET /v1/evolution-network` returned a design packet (`marketplace: false`), and its MCP tool had no input fields. The tracked `worker/worker.js` is v1.6.0 with 14 tools and no `evolution_network` handler. The deployed release is not mapped to an exact source commit. No live write or scoring flow was performed, so the design packet is not evidence that a shared research network is running.

## ECI autonomy ladder (the project's current working definition)

These are ECI's operational autonomy gates. **L5 here is not a consciousness level and does not by itself mean AGI or subjective experience.** The current synthetic loop above is a narrow demonstration, not a promotion result.

| Level | Gate | Current reported state |
|---|---|---|
| L0 | Reliable bounded tools and conformance | Exact arithmetic verifier and shared vectors are present in this repository. |
| L1 | A bounded, supervised tool loop with checks and receipts | The 40-task synthetic lab demonstrates a narrow form; no broad level claim. |
| L2 | Supervised cycles, receipts and a founder stop control | Main-branch roadmap labels this proven; the sealed-result evidence has not been independently reproduced here. |
| L3 | Shadow specialists beat a baseline on at least 20 sealed unseen cases, with an independent judge | Project status is shadow; public result rows and reproducible sealed fixtures are not available in this repository. |
| L4 | An independently accepted external result and fewer than five founder steps per week | Goal; the project reports zero accepted external results. |
| L5 | Sustained self-directed research, self-repair and resource acquisition inside the constitution, under independent audit | Research only; not achieved. Resource actions must remain bounded and explicitly authorized. |
| L6+ | Not defined | Define only after L5 is independently audited and replicated. |

Report capability by domain, include failures and baselines, and do not promote from internal scores, self-reports or a benchmark whose labels the system author controls.

## Separate consciousness research track

Consciousness means subjective experience in the theory-based research literature. There is no single agreed operational test that turns a capability score into proof of subjective experience. The OECD's 2025 technical report describes a draft consciousness indicator that was not included in its beta release; the OECD's five-level capability scales assess abilities, not a definitive consciousness verdict. Butlin and colleagues propose a provisional, theory-derived indicator approach and explicitly caution that satisfying indicators would not establish consciousness with certainty.

If ECI studies this question, keep a separate, theory-explicit evidence ledger. Start with candidate indicators from recurrent processing, global workspace, higher-order/metacognitive, predictive-processing, and attention-schema theories, plus agency and embodiment. For each indicator, publish the system version, architectural evidence, behavioral probe, causal intervention or ablation, alternative explanations, uncertainty, and independent reviewer. A model's statement that it feels or is aware is not evidence by itself. Publish negative results and avoid training a system to perform consciousness-like answers for the test.

This repository currently provides no evidence for these architectural indicators and no evidence of subjective experience. That is a statement about the evidence available here, not a metaphysical verdict.

## Next operational gates

1. Reconcile the deployed Worker version and island counts with the checked-in source and public scorecard; publish a source commit or release hash in `/health`.
2. Publish the immutable sealed-mission packet, truth-generation code, baseline outputs, receipt set and judge protocol for the reported 24-claim result, while preserving the blind labels until evaluation ends.
3. Have a separate evaluator rerun the L2/L3 gates, report accuracy, calibration, abstention, injection resistance, budget, recovery, latency and cost, and publish failures as well as wins.
4. For L4, obtain an accepted external outcome with consent and measure founder dependence; the project currently reports zero accepted outcomes.
5. Keep L5 actions inside an audited constitution with human authorization for consequential resources. Keep consciousness-indicator work as a separate, preregistered programme with relevant experts.

## Sources

- OECD, [AI Capability Indicators Technical Report (2025)](https://www.oecd.org/en/publications/oecd-ai-capability-indicators-technical-report_9cdb3dd1-en.html) — includes a draft consciousness indicator that was not part of the beta release.
- OECD, [Introducing the AI Capability Indicators](https://www.oecd.org/en/publications/2025/06/introducing-the-oecd-ai-capability-indicators_7c0731f0.html) — nine capability domains with five-level scales, published in beta.
- Butlin et al., [Consciousness in Artificial Intelligence: Insights from the Science of Consciousness](https://arxiv.org/abs/2308.08708) — provisional theory-based indicators; indicators are not a definitive proof of consciousness.
- ECI, [L5 autonomy roadmap](L5_ROADMAP.md) and [operational awareness scorecard](SCORECARD.md) — project-authored status and claims, not independent endorsements.
