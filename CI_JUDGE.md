# ECI Shadow — default judge in your CI

**Before merge, your agent's claim goes to ECI. Green receipt = merge allowed.**
Advisory first: the check reports, it does not block, until you choose to require it.

## One line in your repo

Copy [`ci/eci-shadow-judge.yml`](ci/eci-shadow-judge.yml) into your repository as `.github/workflows/eci-shadow-judge.yml`. That is the whole integration:

- `permissions: contents: read` — minimal, no write access
- **No secrets, no token, no account.** Public synthetic endpoint only
- Actions pinned by full commit SHA
- Sends only the PR title+body (truncated, synthetic/public only) as the claim via env vars — never put secrets/private text in a PR title/body; sensitive content is refused by the endpoint (422)
- Advisory honestly: job-level `continue-on-error: true` means the check can NEVER block merge as shipped; remove that line (and require the check in branch protection) for green-receipt-or-no-merge

## How it works

1. PR opens → workflow sends the claim to `eci_verify` at `https://eci-verify.arashmpyuyu.workers.dev/mcp`
2. ECI refutes it, or issues a hash receipt
3. Workflow re-checks the receipt with `receipt_verify` (deterministic recompute)
4. Green receipt in the PR check + badge in your README:

Use YOUR OWN receipt: after your first green run, link the receipt hash from your PR check in your README (do not copy Maria's badge — that is her passport, shown below only as a sample).

Sample: Maria/NIXA, first external contributor, 20/20 — [passport](passport/nixa-maria.md).

## Honest limits

Synthetic/public claims only. A receipt is deterministic hash consistency, **not a signature and not independent evidence**; internal evidence weight 0. Revenue 0. No AGI claim.
Rollback: delete the workflow file, or set `ECI_CI_JUDGE=0` in the workflow env to skip.
