# ECI Verify benchmark v2

Seed `20261226`, 50 synthetic tasks (25 true claims, 25 false claims), real checker and two trivial baselines. Recorded run: Rust Playground, stable release profile, 2026-12-26.

| verifier | true accepted | false accepted | correct | accuracy | balanced accuracy | elapsed | per task |
|---|---:|---:|---:|---:|---:|---:|---:|
| `verify_claim` | 25 | 0 | 50/50 | 100.0% | 100.0% | 1119.89 us | 0.0224 us |
| `always_accept` | 25 | 25 | 25/50 | 50.0% | 50.0% | 106.95 us | 0.0021 us |
| `always_reject` | 0 | 0 | 25/50 | 50.0% | 50.0% | 68.50 us | 0.0014 us |

Packet hash `935a1a6dea004ae261e9938de70e12410358b6a1996655acf6d25deda2aa8d57` (SHA-256 over canonical task lines, rule in `benchmark/README.md`). Correctness counts are deterministic; timings are machine-specific. Cost per task 0 USD (no paid service; excludes hardware, energy and human review). Full packet and recorded run: `benchmark.json`; copy in `expansion/benchmark/results.json`.

This is a synthetic arithmetic smoke test, not a general-intelligence or private-core result. Internal evidence weight 0 until independent reproduction. External submissions: 0. Kill criterion: zero external submission in 30 days.

v1 (seed `20261225`) is superseded: its 50 tasks were all true claims, so an always-accept checker scored 50/50, and its `bench.rs` counted generator flags without invoking a verifier.
