# ECI Synthetic Verifier Benchmark v2

Fixed seed `20261226`, 50 synthetic arithmetic claims (25 true, 25 false), real checker, two trivial baselines included. Synthetic data only. Internal evidence weight 0 until independent reproduction; this is a smoke benchmark for one deterministic checker, not an intelligence claim and not the private ECI core.

## Why v2

v1 is superseded. Its `bench.rs` never called a verifier: it counted its own generator flags as "caught". Its published 50-task packet (`expansion/benchmark/`) contained only true claims, so a checker that always answered "true" also scored 50/50. v2 removes both shortcuts.

## What runs

- **Packet:** fixed-seed generator makes 25 true claims (`expected == a + b`) and 25 false claims (expected is off by a random nonzero delta), then shuffles them with the same RNG. `a` and `b` are in `10..=999`.
- **What a verifier sees:** only `claim` (for example `"416 + 511"`) and `expected` (for example `"927"`). Ground-truth labels live in a separate vector; verifier functions cannot read them.
- **`verify_claim` (under test):** parses both integers, recomputes `a + b` with overflow checking and accepts only if it equals `expected`. Malformed claims and overflow are refused.
- **`always_accept` (baseline):** answers "accept" to every claim.
- **`always_reject` (baseline):** answers "reject" to every claim.

Scoring counts true positives (true claim accepted), false negatives (true claim rejected), false positives (false claim accepted) and true negatives (false claim rejected). Accuracy is correctness over all 50 tasks. Balanced accuracy is the mean of the true-positive rate and true-negative rate; on this equal split both trivial baselines score 50%, so a useful checker must beat them on both error types, not just accuracy. Each verifier runs `ROUNDS = 1000` passes over the 50 tasks for a machine-specific timing estimate.

## Reproduce

From the `benchmark/` directory, with any recent stable Rust compiler (no external crates):

```bash
rustc --edition 2021 -O bench.rs -o eci-bench
./eci-bench            # human-readable tables
./eci-bench --json     # machine-readable results, used for benchmark.json
```

On Windows PowerShell use `.\eci-bench.exe` and `.\eci-bench.exe --json`. Unit tests:

```bash
rustc --edition 2021 --test bench.rs -o eci-bench-tests
./eci-bench-tests
```

## Expected correctness (does not vary by machine)

| verifier | true accepted | true rejected | false accepted | false rejected | correct | accuracy | balanced accuracy |
|---|---:|---:|---:|---:|---:|---:|---:|
| `verify_claim` | 25 | 0 | 0 | 25 | 50/50 | 100.0% | 100.0% |
| `always_accept` | 25 | 0 | 25 | 0 | 25/50 | 50.0% | 50.0% |
| `always_reject` | 0 | 25 | 0 | 25 | 25/50 | 50.0% | 50.0% |

The program asserts the packet is balanced and deterministic in its tests, prints true/false positive and negative counts, elapsed microseconds and microseconds per task. It also prints the packet fingerprint: SHA-256 over one line per task, `id<TAB>claim<TAB>expected<TAB>truth<LF>`. Timings and the dollar cost per task vary by machine and provider; local compute is reported as 0 USD per task because no paid service is called (hardware, energy and human review are not included).

## Files

- `benchmark/bench.rs`: the whole benchmark and its tests.
- `benchmark.json`: checked-in output of `./eci-bench --json` for the recorded run (Rust Playground, stable release profile, 2026-12-26).
- `expansion/benchmark/BENCHMARK.md`: short results note with limits.
- `expansion/benchmark/results.json`: copy of the recorded JSON output.

Compare only same-seed, same-version runs. Report failures and timings honestly; negative results are not hidden.
