# ECI Global Intelligence Lab

An isolated public sandbox where researchers worldwide test algorithms, agents and optimisations without access to the private ECI core.

## Rules
- Synthetic or public data only. No secrets, personal or customer data; sensitive input is refused by design.
- Every result is compared with a named baseline on a fixed seed. Report cost, latency and failures, not only wins.
- Independent judge is not the producer. Internal review has evidence weight 0.
- Only proven improvements, after founder review and approval, may enter the private core.
- Revenue is still 0. No AGI/consciousness/L5 claim. The 5% + fixed-fee figure is a non-binding design probe; licensing and contributor contracts are not settled and no payment is promised.

## How to run an experiment
1. Pick a challenge in `challenges/`.
2. Fork, implement in Rust where code is needed, add tests.
3. Run the benchmark in `benchmark/` and paste the full output table in your PR.
4. State limits honestly. Negative results are welcome and never hidden.
