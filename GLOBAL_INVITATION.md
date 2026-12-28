# Global Invitation to ECI

ECI invites researchers, developers, students, educators, translators, and careful skeptics from anywhere to help improve its public research tools. Participation is asynchronous: choose one small question, run a reproducible check on your own device, and share what happened, including failures.

This is an invitation to contribute through GitHub. It is not a claim that a global collaboration platform, shared compute network, or public credential system is already operating.

## Start here

1. Read [Contributing](CONTRIBUTING.md) and check the [open good-first issues](https://github.com/Arash-Mansourpour/ECI-Showcase/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22).
2. Pick an issue. If none fits, open an issue with one clear question, its expected value, and a narrow first step.
3. Before running an experiment, write down the hypothesis, baseline, metric, data source or seed, and a pass/fail rule.
4. Use synthetic or public data only. Do not send secrets, personal information, customer files, or confidential material.
5. Submit a small pull request with reproduction commands, relevant hashes, test output, failures, and limitations.
6. Ask for a replay by someone who did not author the method before describing a result as independently verified.

## Contribution areas

- **AI and ML:** evaluation, bounded reasoning, failure analysis, and careful learning experiments.
- **Autonomous agents:** planning, tool-use boundaries, retries, interruption, recovery, and reproducible agent evaluation.
- **Robotics and embodied AI:** perception-to-action, navigation, simulation, controller interfaces, and safety-aware evaluation. Hardware work requires separate local authorization and supervision.
- **Multi-agent systems:** MCP/A2A integration tests, permissions, coordination, message handling, and fault injection.
- **Rust and systems:** performance, deterministic behavior, interfaces, and safer execution.
- **Research methods:** falsifiable hypotheses, baselines, metrics, and independent replay.
- **Security:** threat models and tests only on systems you own or are explicitly authorized to assess.
- **Finance research:** historical or synthetic simulations only; no live trading or financial advice.
- **Education and communication:** beginner tasks, accessible documentation, translations, and reproducible examples.

## Autonomy Testbed proposal

The [ECI Autonomy Testbed design](AUTONOMY_TESTBED.md) ([فارسی](AUTONOMY_TESTBED_FA.md)) proposes four gates: offline replay, simulator/sandbox, supervised hardware-in-the-loop, and separately reviewed field testing. Its enforcement gateway is outside the agent and defaults to deny. The [draft run-record template](research/autonomy-run-record.template.json) captures permissions, budgets, fault cases, recovery, evidence, and reviewer decisions.

This is a research design, not an operating service. There is no shared runner, public Testbed task suite, hardware gateway, hidden reviewer set, or remote robot control today. Begin with synthetic traces or simulation; do not connect hardware through the invitation site.

English and Persian are the current invitation languages. Ideas may be raised in another language; include a short English summary when possible so more reviewers can follow the work.

## What contributors can expect

- Public issues and pull requests that show the work and its review status.
- Traceable attribution when a pull request is merged.
- A chance to learn from reproducible methods, negative results, and peer review.
- A route for an accepted change to improve public project material.

A merged pull request is not an intelligence certificate, scientific endorsement, or proof of generalization. No payment, revenue share, public rank, or future access is promised.

## Current limits

- The local Arena and benchmark are fixed synthetic prototypes; they are not blind tests of general capability.
- The live public API is read-only for this path; submission and scoring are not established end to end.
- There is no live global leaderboard, shared compute pool, discovery registry, capability marketplace, or automatic learning loop.
- The repository has no `LICENSE` file. Reuse rights and commercial terms are unsettled; do not contribute proprietary material or assume broad reuse rights.
- External accepted contributors and revenue are currently 0. No AGI, consciousness, or L5 achievement is claimed.

Candidate policy code runs locally with your normal device permissions. Run only code you trust. Security testing must stay within systems you own or have explicit permission to assess.

## Public invitation pages

- [English global invitation](https://tablotabesh7-del.github.io/hub/global-invitation.html)
- [دعوت جهانی به فارسی](https://tablotabesh7-del.github.io/hub/global-invitation-fa.html)
- [Open Evolution Network status](OPEN_EVOLUTION_NETWORK.md)
- [ECI Autonomy Testbed design](AUTONOMY_TESTBED.md)
- [طرح آزمون‌گاه خودمختاری ECI](AUTONOMY_TESTBED_FA.md)
- [Draft autonomy run-record template](research/autonomy-run-record.template.json)
- [Current network work in PR #24](https://github.com/Arash-Mansourpour/ECI-Showcase/pull/24)
