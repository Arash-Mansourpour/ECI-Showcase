# Public missions

Each mission: synthetic claims (a + b = claimed_sum?) to confirm (1) or
refute (0), generated deterministically from the seed:

- a = (seed + i*37) % 90 + 10
- b = (seed + i*53) % 90 + 11
- claim is false when (seed + i*29) % 7 < 3, then
  claimed_sum = a + b + (i % 5) + 1, else claimed_sum = a + b

Baseline is the accept-all solver (answer 1 to everything). A
submission counts only above baseline. The verifier commit is
SHA-256 of `claim-mission|seed=<seed>|n=<n>|expected=<comma 0/1 vector>`,
published before submissions open, so the verifier cannot move after
seeing answers. Recompute it yourself from the seed.

| Mission | Cell | Seed | n | Baseline |
|---|---|---:|---:|---:|
| mission-001-verification | verification | 20261226 | 20 | 11/20 |
| mission-002-coding | coding | 20261227 | 20 | 11/20 |
| mission-003-collective | collective-intelligence | 20261228 | 20 | 12/20 |
