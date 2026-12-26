# Evolution ledger format

Append-only, hash-chained. One JSON object per line:

```json
{"seq": 0, "kind": "join", "island": "alpha-1",
 "detail": "cell=verification", "prev_hash": "genesis",
 "hash": "<sha256 of seq|kind|island|detail|prev_hash>"}
```

Kinds: `join`, `mission`, `compete`, `cooperate`, `recombine`,
`prune`. Every entry commits to the previous hash; editing any past
entry breaks every later hash. Verification is recomputation — no
trust in the operator required.

Genesis state (2026-12-26): seed islands monad-core, maria-ring1,
fbro-ring1 are records only. External islands 0, evolution rounds
with external islands 0, revenue 0.
