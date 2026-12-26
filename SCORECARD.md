# Operational Awareness Scorecard (live-measured 2026-12-26)

- Public API/MCP health: 200, 8 tools, synthetic-only, sensitive refusal 422
- Health latency sample (5 calls): 0.53–1.03s, median ~0.71s
- Verifier unseen sealed 24 claims: ECI 24/24 vs accept-all baseline 12/24; independent OVH Qwen judge 24/24 agreement
- External users/islands/contributors: 0 (forks are not contributors)
- Revenue: 0
- Dependence: founder steps still required for connect/identity/payment only

Reproduce: curl https://eci-verify.arashmpyuyu.workers.dev/health and /missions
