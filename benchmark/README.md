# ECI Synthetic Verifier Benchmark v3

Fixed seed `20261227`, 100 synthetic arithmetic claims (50 true, 50 false) across 10 claim families, a real exact-rational verifier, and three honest baselines. Synthetic data only. Internal evidence weight 0 until independent reproduction; this is a smoke benchmark for one deterministic checker, not an intelligence claim and not the private ECI core.

## Why v3

- v1 is superseded: its `bench.rs` never called a verifier (it counted its own generator flags as "caught") and its published packet contained only true claims.
- v2 is superseded: it tested only `a + b = c` unsigned integer addition with 50 tasks, so it did not exercise precedence, parentheses, decimals, division, unary signs, nested expressions or rational arithmetic.
- v3 keeps v2's balanced, stratified, fixed-seed design and evaluates an exact-rational parser/verifier against harder categories and edge cases. The v2-style integer-sum checker is kept as a weak baseline to make the coverage gain visible.

## What runs

- **Packet:** `CATEGORIES.len() * 10 = 100` tasks. Each of 10 categories contributes 5 true and 5 false claims; rows are then Fisher-Yates shuffled with the same RNG. Categories: `addition`, `subtraction`, `multiplication`, `division_exact`, `precedence`, `parentheses`, `decimals`, `unary_negative`, `nested`, `fractions`.
- **What a verifier sees:** only `Task { id, category, claim }`. Ground-truth labels live in a separate vector and are never part of `Task`, so verifier functions cannot read them.
- **`verify_claim` (under test):** the exact-arithmetic verifier `eci-exact-arithmetic-v3` (same semantics as `conformance/` and `verifier/`). It tokenizes `+ - * / ( ) =`, decimals, unary signs and ASCII digits; evaluates with exact reduced rationals (`i128` numerator/denominator, bounded at `10^15`) and accepts only a `verified_true` verdict. Malformed input, overflow, division by zero, multiple equals and sensitive patterns fail closed.
- **`always_accept` (baseline):** accepts every claim.
- **`always_reject` (baseline):** rejects every claim.
- **`integer_sum_v2` (baseline):** the previous `a + b = c` unsigned-integer checker. It can only solve the `addition` category and fails closed everywhere else.

Scoring records true positives (true claim accepted), false negatives (true claim rejected), false positives (false claim accepted) and true negatives (false claim rejected). Reported metrics: accuracy, balanced accuracy, precision, recall, F1 and MCC. `ROUNDS = 1000` passes over the 100 tasks give a machine-specific timing estimate. Per-category correctness and a 14-case robustness suite (exact decimals, precedence, Persian digits, unbounded difference, division by zero, overflow, missing/multiple equals, malformed number, unexpected character, credential, long digit sequence, email, too long) are also recorded.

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

| verifier | TP | FN | FP | TN | correct | accuracy | balanced | F1 | MCC |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `verify_claim` | 50 | 0 | 0 | 50 | 100/100 | 100.0% | 100.0% | 1.000 | 1.000 |
| `always_accept` | 50 | 0 | 50 | 0 | 50/100 | 50.0% | 50.0% | 0.667 | 0.000 |
| `always_reject` | 0 | 50 | 0 | 50 | 50/100 | 50.0% | 50.0% | 0.000 | 0.000 |
| `integer_sum_v2` | 5 | 45 | 0 | 50 | 55/100 | 55.0% | 55.0% | 0.182 | 0.229 |

Per category, `verify_claim` scores `10/10` in all 10 categories; `integer_sum_v2` scores `10/10` only in `addition` and `5/10` (the true negatives) elsewhere. Robustness suite: `14/14` passed.

The program asserts the packet is balanced, stratified and deterministic in its tests, and prints the packet fingerprint: SHA-256 over one line per task, `id<TAB>category<TAB>claim<TAB>truth<LF>`. Recorded packet hash: `6e967aa8d08bd35ef421d413c63b8200434faa1d416f4822927df3f69b28e6f3`.

Timings and dollar cost per task vary by machine and provider; local compute is reported as 0 USD per task because no paid service is called (hardware, energy and human review are not included).

## Files

- `benchmark/bench.rs`: the whole benchmark and its tests.
- `benchmark.json`: checked-in output of `./eci-bench --json` for the recorded run (Rust Playground, stable release profile, 2026-12-26).
- `expansion/benchmark/BENCHMARK.md`: short results note with limits.
- `expansion/benchmark/results.json`: byte-identical copy of the recorded JSON output.
- `conformance/`: cross-language conformance vectors used by the JS, Python and Rust verifiers.

Compare only same-seed, same-version runs. Report failures and timings honestly; negative results are not hidden.
