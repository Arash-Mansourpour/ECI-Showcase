# Operational Awareness Scorecard (project report + read-only check, 2026-12-26)

- Current read-only health and MCP tool list: live v1.7.0/15 tools; tracked Worker v1.6.0/14 tools; exact deployed commit unknown. No write/scoring flow tested in this update.
- Earlier health latency sample (5 calls): 0.53–1.03s, median ~0.71s; historical sample, not re-measured here.
- Project-reported verifier result: 24/24 sealed claims vs accept-all baseline 12/24; project-reported OVH Qwen judge agreement 24/24. This update did not inspect the sealed cases, raw receipts, or judge process; internal evidence weight remains 0.
- External users/islands/contributors: 0 (forks are not contributors)
- Revenue: 0
- Dependence: founder steps still required for connect/identity/payment only

Reproduce: curl https://eci-verify.arashmpyuyu.workers.dev/health and /missions
