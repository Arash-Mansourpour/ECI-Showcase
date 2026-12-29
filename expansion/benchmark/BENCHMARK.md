# ECI Verify benchmark v1

Seed 20261225, 50 synthetic tasks, passed 50/50,
elapsed 0.0002s, cost per task 0 (local deterministic). Packet hash `4b4a7b16ff815977`.
External submissions: 0. Kill criterion: zero external submission in 30 days.

## Replay the published synthetic cases

Use Python 3 and the repository's [local verifier](../../mcp-server/eci_verify_server.py). No packages, credentials or network calls are needed. The [published packet](results.json) refers to a generator called `build_artifacts.py` that is absent from this checkout. You can still reproduce the verdicts using the saved inputs.

1. From the repository root, record `git rev-parse HEAD` and `python --version`.
2. Save the following as `replay.py` in that directory. Run `python replay.py` with assertions enabled.

```python
import json
import runpy
from pathlib import Path

packet = json.loads(Path("expansion/benchmark/results.json").read_text(encoding="utf-8"))
verify = runpy.run_path("mcp-server/eci_verify_server.py")["verify"]
rows = packet["rows"]
assert packet["seed"] == 20261225
assert len(rows) == packet["n_tasks"]
passed = 0
for index, row in enumerate(rows):
    result = verify(row["claim"], row["expected"])
    assert result["ok"], index
    verdict = result["receipt"]["verdict"]
    assert verdict == row["verdict"], index
    passed += int(verdict)
assert passed == packet["passed"]
assert passed / len(rows) == packet["accuracy"]
print(f"{passed}/{len(rows)} passed, all verdicts matched")
```

Expect `50/50 passed, all verdicts matched`. A row assertion reports the zero-based index of the first mismatch. Compare that row's claim and expected value with the verifier response before reporting the discrepancy. Include the commit and Python version in your report.

This checks the stored cases, pass count and accuracy. It does not regenerate the packet, reproduce timing or establish independent performance. The [Rust benchmark](../../benchmark/README.md) uses a different seed and mixes correct and incorrect claims. Keep its results separate.
