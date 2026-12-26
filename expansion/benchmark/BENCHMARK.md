# ECI Verify benchmark v3

Seed `20261227`, 100 synthetic tasks (50 true claims, 50 false claims) across 10 claim families, a real exact-rational checker and three baselines. Recorded run: Rust Playground, stable release profile, 2026-12-26.

| verifier | TP | FN | FP | TN | correct | accuracy | balanced accuracy | F1 | MCC | per task |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `verify_claim` | 50 | 0 | 0 | 50 | 100/100 | 100.0% | 100.0% | 1.000 | 1.000 | 0.9615 us |
| `always_accept` | 50 | 0 | 50 | 0 | 50/100 | 50.0% | 50.0% | 0.667 | 0.000 | 0.0021 us |
| `always_reject` | 0 | 50 | 0 | 50 | 50/100 | 50.0% | 50.0% | 0.000 | 0.000 | 0.0014 us |
| `integer_sum_v2` | 5 | 45 | 0 | 50 | 55/100 | 55.0% | 55.0% | 0.182 | 0.229 | 0.0262 us |

Per category (`verify_claim`): `10/10` in all 10 categories. `integer_sum_v2`: `10/10` in `addition`, `5/10` in each of the other nine. Robustness suite: `14/14` passed (exact decimals, precedence, Persian digits, unbounded difference, division by zero, overflow, syntax errors, sensitive refusals, length limit).

Packet hash `6e967aa8d08bd35ef421d413c63b8200434faa1d416f4822927df3f69b28e6f3` (SHA-256 over canonical task lines, rule in `benchmark/README.md`). Correctness counts are deterministic; timings are machine-specific. Cost per task 0 USD (no paid service; excludes hardware, energy and human review). Full packet and recorded run: `benchmark.json`; copy in `expansion/benchmark/results.json`.

This is a synthetic arithmetic smoke test, not a general-intelligence or private-core result. Internal evidence weight 0 until independent reproduction. External submissions: 0. Kill criterion: zero external submission in 30 days.

Superseded: v1 (seed `20261225`) had only true claims and no real verifier call; v2 (seed `20261226`) had 50 balanced tasks but only integer addition.
