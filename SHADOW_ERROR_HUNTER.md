# ECI Shadow Error Hunter — سایهٔ شکارچی خطا
Owner: Arash Mansourpour. Shadow only; internal weight 0; revenue 0; no AGI claim.
On top of the Shadow Self-Testing Twin (SHADOW_TWIN.md): every day 100 boundary
cases are built where main and twin rules disagree. Both predictions are
SHA-256 hash-committed before the outcome. A main-system error becomes a
candidate rule plus a regression case that must pass; the same error signature
again scores 0, so repeats cannot be farmed. The weekly hardest error is
published for refutation via Claim-Refutation Olympics (OLYMPICS.md); Agent
Passport holders (PASSPORT.md) are invited. Promotion requires unseen n>=20 +
independent judge. Rollback: ECI_SHADOW_ERROR_HUNTER=0.
Rust crate: eci-shadow-error-hunter.
Day 1 (2026-12-27): tests 12/12, fuzz 300, synthetic hunt n=100 main errors 48,
repeats 45 scoring 0, hunter score 3 distinct signatures, regressions 48/48
passing (internal, weight 0).
