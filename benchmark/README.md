# Public Benchmark

Fixed seed 20261226, 50 synthetic verifier tasks, baseline included.

```bash
cd benchmark && ~/.cargo/bin/rustc -O bench.rs -o /tmp/eci-bench && /tmp/eci-bench
```

Cost table is printed by the program: tasks, correct, accuracy, elapsed microseconds, cost per correct task. Compare only same-seed runs. Internal evidence weight 0 until independent reproduction.
