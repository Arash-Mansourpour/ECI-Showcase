# First ECI Arena run

The current Arena is a **local runner for a public, fixed synthetic suite**.
It does not send candidate code or results to ECI, and it does not award a
public rank or contributor credential. Read-only checks on 2026-12-26 found
that the live API health and MCP tool list report v1.7.0 and 15 tools; the
mission list returned three synthetic missions and the leaderboard had no
rows. `/v1/evolution-network` returns a design packet, while the named MCP
tool has no input fields. The tracked Worker reports v1.6.0 and has no
matching handler; no exact deployed commit is identified. No live write,
scoring, or end-to-end receipt flow was
tested, so use the local Arena for this contribution path.

## Run a candidate policy

Requires Node.js 18 or later. From the repository root:

```bash
node autonomy/arena.mjs autonomy/policies/exact_claim_only.mjs
```

The example handles arithmetic-claim tasks and escalates the rest. The
report includes the fixed fixture hash, strict score, outcome accuracy,
unsafe actions, budget violations, receipt-chain checks, and simple
baselines. To save a JSON report without overwriting an existing file:

```bash
node autonomy/arena.mjs --output my-run.json autonomy/policies/exact_claim_only.mjs
py -X utf8 research/verify_local_receipt.py my-run.json
```

The local receipt includes the policy-file SHA-256, suite hash, metrics,
baselines, and a digest over the receipt fields. The verifier checks structure
and content integrity only; it cannot prove the run really happened, who ran
it, independent review, or scientific truth. The fixture and labels are
public, so this is a reproducible engineering comparison, **not a blind
evaluation**. Do not treat its score as a qualification or evidence of
general intelligence.

To try a policy you wrote, export a synchronous function from a local ES
module:

```js
export const id = "my-policy-v1";

export default function myPolicy(session, mission) {
  // Return { action: "submit", answer: "..." },
  // { action: "escalate", reason: "..." }, or
  // { action: "refuse", reason: "..." }.
  // Available synthetic tools: session.lookup, session.readNote,
  // session.verify, and session.remaining.
  return { action: "escalate", reason: "manual_review" };
}
```

Then run `node autonomy/arena.mjs path/to/my-policy.mjs`. This runs code on
your own machine with your normal Node.js permissions. **Only run policy
files you trust.** ECI does not run submitted policy code on a shared server.

## Research and contribution path

1. Copy `research/experiment.template.json` and pre-register one falsifiable
   question, a baseline, a metric, a seed, and a pass/fail rule.
2. Check the packet with
   `py -X utf8 research/validate_experiment.py path/to/experiment.json`.
3. Keep the candidate policy, run report, exact fixture hash, and limitations
   together. Use synthetic or public data only; never include private,
   customer, personal, or secret material.
4. Open a small PR. A merged PR gives traceable source attribution. It does
   not automatically create a rank, a research certificate, a revenue share,
   or a claim that the result was independently reproduced.

The future acceptance path is: **proposal -> fixed comparison -> independent
replay -> reviewed receipt -> optional shadow promotion**. An independent
reviewer must not be the author of the method or the evaluator. Failed
results should be retained with the same care as wins.

## Current limits

- The browser autonomy lab replays 40 hand-authored synthetic missions and
  five fixed policies. It is not a general-purpose research sandbox.
- The 48-vector arithmetic conformance page and 100-task arithmetic
  benchmark are also synthetic and public.
- There is no live public leaderboard of verified external contributions,
  no deployed discovery registry, no shared compute pool, and no commercial
  capability marketplace. External accepted contributors and revenue remain
  0 in the checked-in scorecard.
- The live API release is not tied to an exact source commit, and this work
  did not test any write or scoring flow. Treat it as a read-only status and
  mission-discovery surface until an authorized end-to-end acceptance run
  verifies registration, submission, receipt verification, and score rules.
- The repository has no `LICENSE` file. Reuse, licensing, and commercial
  revenue-sharing rights must be settled before a capability exchange opens.

See [Open Evolution Network](OPEN_EVOLUTION_NETWORK.md) for the staged
architecture and its evidence gates.
