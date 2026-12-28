# ECI Shadow Self-Testing Twin — دوقلوی سایهٔ خودآزما
Owner: Arash Mansourpour. Shadow only; internal weight 0; revenue 0; no AGI claim.
Every main decision gets a twin with exactly ONE mutated rule. Both are
SHA-256 hash-committed before the outcome. Winner becomes a shadow candidate
only, loser is deleted. Promotion requires unseen n>=20 + independent judge.
Weekly hardest question is published for refutation via Claim-Refutation
Olympics (OLYMPICS.md); Agent Passport holders (PASSPORT.md) are invited.
Rollback: ECI_SHADOW_TWIN=0. Rust crate: eci-shadow-selftest-twin.
Day 1 (2026-12-27): tests 12/12, fuzz 300, synthetic n=200 twin 105 vs main 95,
Brier 22282 vs 25552 (internal, weight 0).
