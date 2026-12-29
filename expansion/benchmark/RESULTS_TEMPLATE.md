# Benchmark submission

Copy this page for a new run. Keep the published [reference packet](results.json) intact. Use synthetic inputs only.

- Revision and command used
- Runtime, hardware and any relevant settings
- Link to the synthetic result packet
- Review status (internal, external submission or independently reproduced)

| Run | Seed | Seat | Passed | Tasks | Accuracy | Elapsed (s) | Cost per task | Currency | Packet hash |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| [name] | [seed] | [seat] | [passed] | [n_tasks] | [accuracy] | [elapsed_s] | [cost_per_task] | [unit] | [packet_hash] |

Use one row per measured seat. Replace each placeholder before submitting.

- Count passing verdicts in `rows` and divide by the total task count for accuracy on a 0–1 scale. Use N/A if there are no tasks.
- Copy the seat and cost from the corresponding `cost_table` entry. Label estimates and use N/A for unknown costs. Reserve zero for a known zero cost.
- Include the full packet hash. State whether setup time is included in elapsed time.
- Summarize failures and differences from the reference run. Internal results alone do not establish independent performance.
