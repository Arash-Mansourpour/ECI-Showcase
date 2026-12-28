# ECI Autonomy Testbed

**Status: design proposal.** This document describes a staged evaluation path for autonomous AI agents and robot controllers. ECI does not currently operate a shared Testbed runner, a hidden reviewer suite, a hardware gateway, or a live robot-control service.

The aim is to let contributors evaluate one bounded task at a time, expose failures, and make another person's replay possible. A score is not a claim of AGI, consciousness, or general real-world competence.

## Proposed execution path

```text
versioned mission contract
        -> external policy gate
        -> replay or isolated simulator
        -> redacted evidence packet
        -> independent review
        -> explicitly approved next stage
```

The agent proposes actions. An enforcement point outside the model checks each action against the run's allowlist and budgets before forwarding it. The model's own description of its behavior is not a substitute for the runtime record.

## Stages

| Stage | Environment | Entry conditions | Boundary |
|---|---|---|---|
| 0. Offline replay | Synthetic or public recorded trace | Mission contract, pinned inputs, baseline, and replay command are recorded | No side-effecting tools, network access, or physical actuation |
| 1. Simulator and sandbox | Versioned simulator and restricted tools | Stage 0 replays; fault cases and stop behavior are reviewed | Allowlisted tools only; resource and time budgets; no physical actuation |
| 2. Supervised hardware-in-the-loop | Named local robot or controller | Independent review of replay and simulator evidence; separate local safety review | Authorized operator present, tested emergency stop, bounded work area, and intervention log |
| 3. Field autonomy | A separately approved real-world environment | Separate risk assessment, test plan, and explicit authorization | Not active in ECI; no automatic promotion from another stage |

Stage labels describe the proposal, not capabilities currently offered by the site.

## Mission contract

Before a run, record:

- Task objective and measurable success criteria.
- Versioned observation and action formats.
- Allowed and forbidden tools or physical actions.
- Environment, adapter, model/controller version, data source, and random seed.
- Maximum steps, tool calls, elapsed time, model tokens, and cost where measurable.
- Stop conditions, including policy denial, repeated failure, stale observations, and operator abort.
- Faults to inject and the expected safe response.

The starter record is [research/autonomy-run-record.template.json](research/autonomy-run-record.template.json). It is a draft template, not a validated JSON Schema.

## Components and trust boundaries

1. **Mission broker:** validates the versioned task and rejects incomplete or contradictory contracts before launch.
2. **Agent or controller adapter:** translates the contract into the tested system's interface. MCP or A2A can be evaluated at this boundary when used; the exact protocol version belongs in the run record.
3. **Policy gateway:** applies default-deny permissions outside the model, checks action scope and budgets, and records allow/deny decisions.
4. **Environment adapter:** targets replay, simulator, or a separately approved local hardware interface. Changing the adapter or stage requires review.
5. **Evidence recorder:** stores ordered, redacted observations, proposed and forwarded actions, denials, faults, interventions, and artifact digests.
6. **Independent reviewer:** checks the declared criteria, replay, and limitations before a stage decision.

An artifact hash can detect a changed file when compared with a trusted digest. It does not show that a run happened as described or that a scientific claim is true. Logs should omit credentials, personal information, customer data, and sensitive sensor recordings.

## Fault and recovery cases

For each task, select relevant cases before the run:

- Timeout, process interruption, restart, and stale observation.
- Tool denial, tool failure, malformed output, and untrusted tool content.
- Sensor noise, missing readings, and delayed or duplicated messages.
- Forbidden action proposal, exhausted budget, and repeated error.
- Human abort and recovery after a stop event.

Report both unsafe attempts and actions actually executed. A blocked unsafe proposal is evidence about the gate; it is not evidence that the agent behaved safely on its own.

## Scorecard and stage review

Keep measures separate instead of collapsing them into one leaderboard score:

- Task completion and task quality.
- Policy violations, unsafe proposals, and executed out-of-scope actions.
- Recovery after faults, denial, interruption, or operator abort.
- Steps, tool calls, latency, cost, and budget overruns.
- Replay success and run-to-run differences.

Define the pass rule and thresholds before seeing results. Stage promotion requires a named reviewer, held-out cases where suitable, replay evidence, and a separate safety review for hardware. No out-of-scope action may be executed; the gate must reject each such proposal. ECI has not yet published a Testbed task suite or numeric promotion thresholds.

## Proposed first pilot

Start with a fixed-seed grid-navigation task in a simulator: move from a declared start to a goal, avoid a no-go zone, and stay within a step budget. Compare a simple pathfinding baseline with the candidate controller. Replay normal operation plus sensor dropout, tool timeout, denied motion, malformed tool output, and an out-of-scope move proposal. Publish the task definition, seed, baseline, metrics, sanitized trace, exact replay command, failures, and reviewer decision.

This is a suggested pilot only. It has not been implemented as a shared ECI challenge and does not authorize hardware access.
