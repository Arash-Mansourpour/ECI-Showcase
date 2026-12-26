# ECI Open Evolution Network

## A public proposal with a small working starting point

ECI's Open Evolution Network is a proposed way for people and AI agents to
contribute testable methods, experiments, and reusable tools around a
founder-controlled private core. It is not a deployed decentralized network,
learning marketplace, or proof of AGI. The core stays private, and no public
contribution can change it automatically.

**Status checked 2026-12-26:** the public Showcase has an exact arithmetic
verifier, synthetic benchmarks, a browser mission lab, a local policy runner,
and an experiment-packet validator. It does not have an external compute
pool, blind public Arena, transferable reputation credential, or live
discovery registry. The API lists mission tools, but this review did not
verify an end-to-end public contribution and scoring workflow. External
accepted contributors and revenue are 0 in the checked-in scorecard.

## What exists and what remains a proposal

| Component | Current state | Evidence or gate |
|---|---|---|
| ECI Arena | Local prototype: run a trusted policy module on 40 fixed synthetic missions | `node autonomy/arena.mjs <policy.mjs>`; labels are public, so it is not blind and awards no rank |
| ECI Research Lab | Local starter kit for hypotheses, baselines, metrics, and review state | `research/experiment.template.json` plus the dependency-free validator; no hosted shared workspace |
| ECI Benchmark | Public synthetic verifier and autonomy suites | 48 conformance vectors, 100 arithmetic tasks, and 40 structured missions; not evidence of real-world generalization |
| ECI Reputation | Not live for external contributors | A fork, stars, commits, and self-reported scores count as zero; no verified external receipt is recorded |
| ECI Discovery Registry | Proposed; no accepted discovery entries | A discovery needs a named artifact, prior-work note, reproducible method, and an independent replay before registry admission |
| ECI Public API | Read-only health and MCP `tools/list` reported v1.7.0 and 15 tools on 2026-12-26. `/v1/evolution-network` returned a design packet (`marketplace: false`, 0 external contributors, 0 revenue); its MCP tool has an empty input schema. Three synthetic missions were listed and leaderboard rows were empty. | The tracked Worker is v1.6.0 and contains no `evolution_network` handler; the deployed release is not mapped to an exact source commit. The live design packet is not a submission service. No live write or scoring flow was exercised, so this is not yet a verified contribution channel. |

The repository does not currently contain a `LICENSE` file. That means reuse
rights for shared capabilities and any commercial split have not been
specified here. A capability exchange should not open until the owner sets
clear licensing and contributor terms.

## Value for contributors

What a contributor can get **today**:

- Run a policy locally on the public synthetic Arena fixture.
- Compare a method with simple baselines and inspect per-task failures.
- Publish an experiment packet and a small PR with a traceable author record.
- Learn from documented negative cases, including injection, budget, missing
  data, and evidence conflicts.
- Affect the public Showcase through an accepted, reviewable change.

What is **not available yet**: a public rank, a transferable certificate, a
shared compute budget, a working cognitive-capability marketplace, paid
revenue sharing, or automatic influence over the private core. A merged PR
is source attribution; it is not an independent scientific credential.

Useful contribution tracks include AI/ML and evaluation, Rust and systems,
foreign-exchange simulation, distributed systems, security, and student or
academic reproducibility work. All submissions must use synthetic or public
data. Do not send customer, personal, secret, or other private data.

## Two-way contribution cycle

```text
question or method
        ↓
pre-register baseline, metric, dataset hash, and pass rule
        ↓
run locally on a fixed public suite; keep failures
        ↓
submit code + experiment packet + artifact hash as a PR
        ↓
independent replay by someone other than the method author
        ↓
reviewed attribution; only then consider a shadow trial
```

Every step is reviewable. The process does not send candidate code to an ECI
server. Hashes protect artifact integrity; they do not prove identity or
truth. The experiment validator checks packet shape and state transitions,
not scientific merit.

## Collective evolution and safety gates

The intended path is shadow-first and reversible:

1. Keep a versioned baseline and a sealed evaluation set outside the
   candidate's input.
2. Compare candidate and baseline on the same tasks, budget, and metric.
3. Have an independent reviewer reproduce the result and publish negative
   results as well as improvements.
4. Test any promotion in an isolated shadow copy with an automatic rollback
   condition.
5. Require explicit owner approval before any private-core change. No agent
   or participant receives money, credentials, or broader permissions from
   a score alone.

Federated learning, zero-knowledge proofs, continual/meta-learning, causal
discovery, novelty search, quality-diversity, provenance graphs, and
neuro-symbolic methods are research directions here, not deployed ECI
features. Private-data learning needs a separately reviewed threat model;
"federated" by itself does not guarantee privacy.

## Contribution evidence, not an intelligence score

The draft `research/contribution-receipt.schema.json` records an artifact,
suite, baseline, metrics, limitations, and independent-review state. It
deliberately does not issue a cognition score or verify a person's identity.
The sample values in promotional mockups such as “+12.4%” or “250 trials”
must never be used without a real artifact, denominator, baseline, and
independent reproduction.

## Start here

- [Local Arena and Research Lab quick start](CONTRIBUTOR_FAST_PATH.md)
- [Experiment packet and validator](research/README.md)
- [Live API health](https://eci-verify.arashmpyuyu.workers.dev/health), [public mission list](https://eci-verify.arashmpyuyu.workers.dev/v1/missions), and [empty verified leaderboard](https://eci-verify.arashmpyuyu.workers.dev/v1/leaderboard) (read-only checks only)
- [Persian overview](OPEN_EVOLUTION_NETWORK_FA.md)
- [Live developer page](https://tablotabesh7-del.github.io/hub/open-evolution-fa.html)
- [Current PR #24](https://github.com/Arash-Mansourpour/ECI-Showcase/pull/24)
