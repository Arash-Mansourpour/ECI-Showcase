# ECI Hub: guest tool, benchmark, challenge, collaborators

By **Arash Mansourpour**. Verified outcomes, not claims. Revenue and accepted customer results are still **0**.

- Free guest tool `eci_verify` v3 (exact rational arithmetic, Persian/ASCII digits, shareable SHA-256 receipt, synthetic data only): https://tablotabesh7-del.github.io/hub/
- Verifier conformance tests page (48 shared vectors): https://tablotabesh7-del.github.io/hub/tests.html
- Operational Loop lab (40 synthetic missions; replayable in-browser): https://tablotabesh7-del.github.io/hub/autonomy.html
- Open Evolution Network (local Arena runner, reproducible experiment starter kit, and explicit limits): https://tablotabesh7-del.github.io/hub/open-evolution-fa.html
- Persian bank-reconciliation pilot page (900,000 Toman, half prepay, half after written approval, no prior-customer claim, no guaranteed result): https://tablotabesh7-del.github.io/hub/#recon
- Public benchmark `eci-verify-benchmark-v3`, 100 balanced synthetic tasks across 10 claim families, seed 20261227: https://tablotabesh7-del.github.io/hub/benchmark.json (live) and [source and recorded results](benchmark/README.md). Supersedes v1 and v2.
- Challenge «ادعای عامل را رد کن» (synthetic data, executable judge, reputation prize, no cash prize): https://tablotabesh7-del.github.io/hub/#challenge
- The 5% + fixed-fee figure is a non-binding design probe only. Licensing and contributor contracts are not settled; no payment is promised, and revenue is still 0.
- Agent card: https://tablotabesh7-del.github.io/hub/agent-card.json

Read-only worker status checked 2026-12-26: live `/health` and MCP `tools/list` report v1.7.0 and 15 tools; `/v1/missions` lists three synthetic missions; `/v1/leaderboard` has no rows; health reports zero external users and revenue. `/v1/evolution-network` returns a design packet, not a submission service; its MCP tool has an empty input schema. Tracked `worker/worker.js` reports v1.6.0 and has no matching handler; the deployed version is not mapped to an exact source commit. No write, scoring, or mission submission was performed. The live GitHub Pages hub runs the exact-arithmetic verifier client-side.

The operational loop is a narrow synthetic regression demo, not an AGI or consciousness result. Its 40/40 reference score is conformance by construction. See [AGI_PATH.md](AGI_PATH.md) for the latest project-reported autonomy gates and the separate, theory-based consciousness research track.
