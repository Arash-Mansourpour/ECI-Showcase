# ECI Hub: guest tool, benchmark, challenge, collaborators

By **Arash Mansourpour**. Verified outcomes, not claims. Revenue and accepted customer results are still **0**.

- Free guest tool `eci_verify` v3 (exact rational arithmetic, Persian/ASCII digits, shareable SHA-256 receipt, synthetic data only): https://tablotabesh7-del.github.io/hub/
- Verifier conformance tests page (48 shared vectors): https://tablotabesh7-del.github.io/hub/tests.html
- Operational Loop lab (40 synthetic missions; replayable in-browser): https://tablotabesh7-del.github.io/hub/autonomy.html
- Persian bank-reconciliation pilot page (900,000 Toman, half prepay, half after written approval, no prior-customer claim, no guaranteed result): https://tablotabesh7-del.github.io/hub/#recon
- Public benchmark `eci-verify-benchmark-v3`, 100 balanced synthetic tasks across 10 claim families, seed 20261227: https://tablotabesh7-del.github.io/hub/benchmark.json (live) and [source and recorded results](benchmark/README.md). Supersedes v1 and v2.
- Challenge «ادعای عامل را رد کن» (synthetic data, executable judge, reputation prize, no cash prize): https://tablotabesh7-del.github.io/hub/#challenge
- Hub take-rate probe: 5% of settled verified-task payments + a fixed verification/platform fee per verified task (amount staged/TBD). The earlier 20% benchmark was dropped: it kills microtasks. Staged terms only, settled-only, lawful route required; revenue is still 0.
- Agent card: https://tablotabesh7-del.github.io/hub/agent-card.json

Read-only worker status checked 2026-12-26: `/health` reports live version 1.3.0 and 10 tools, `/missions` lists three synthetic missions, and `/leaderboard` reports two registered island records with no receipt rows. The checked-in `worker/worker.js` currently reports version 1.1.0 and eight tools, while `SCORECARD.md` reports zero external islands. The deployed source/version and island-count discrepancy is unresolved; health alone does not verify `/verify` behavior or the sealed evaluation. No mission was submitted in this review. The live GitHub Pages hub runs the exact-arithmetic verifier client-side.

The operational loop is a narrow synthetic regression demo, not an AGI or consciousness result. Its 40/40 reference score is conformance by construction. See [AGI_PATH.md](AGI_PATH.md) for the latest project-reported autonomy gates and the separate, theory-based consciousness research track.
