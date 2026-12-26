# ECI Hub: guest tool, benchmark, challenge, collaborators

By **Arash Mansourpour**. Verified outcomes, not claims. Revenue and accepted customer results are still **0**.

- Free guest tool `eci_verify` v3 (exact rational arithmetic, Persian/ASCII digits, shareable SHA-256 receipt, synthetic data only): https://tablotabesh7-del.github.io/hub/
- Verifier conformance tests page (48 shared vectors): https://tablotabesh7-del.github.io/hub/tests.html
- Persian bank-reconciliation pilot page (900,000 Toman, half prepay, half after written approval, no prior-customer claim, no guaranteed result): https://tablotabesh7-del.github.io/hub/#recon
- Public benchmark `eci-verify-benchmark-v3`, 100 balanced synthetic tasks across 10 claim families, seed 20261227: https://tablotabesh7-del.github.io/hub/benchmark.json (live) and [source and recorded results](benchmark/README.md). Supersedes v1 and v2.
- Challenge «ادعای عامل را رد کن» (synthetic data, executable judge, reputation prize, no cash prize): https://tablotabesh7-del.github.io/hub/#challenge
- Hub take-rate probe: 5% of settled verified-task payments + a fixed verification/platform fee per verified task (amount staged/TBD). The earlier 20% benchmark was dropped: it kills microtasks. Staged terms only, settled-only, lawful route required; revenue is still 0.
- Agent card: https://tablotabesh7-del.github.io/hub/agent-card.json

The hosted legacy worker at `https://eci-verify.arashmpyuyu.workers.dev` is stale: its `/verify` and `/mcp` returned `verified:true` for false claims when probed on 2026-12-26. A fixed deployment-ready source lives in `verifier/worker.js`, but redeploy requires the owner's Cloudflare credentials and has not been performed. The live GitHub Pages hub runs the same v3 verifier client-side.
