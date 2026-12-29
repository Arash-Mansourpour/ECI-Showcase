# Propose a skill

Copy this draft into your proposal. Replace the sample name, description, version and owner with synthetic examples or a public project alias. Keep the `skill:` prefix and check that the ID is unique in [the registry](registry.json).

```json
{
  "id": "skill:sample-total",
  "name": "sample-total",
  "description": "Check totals for synthetic line items",
  "version": "0.1.0",
  "owner": "example-team",
  "verifier": "executable_tests",
  "quarantine": "promotion only after verifier filter",
  "prev_hash": "<previous registry head>",
  "entry_hash": "<computed entry hash>",
  "signature": {
    "type": "sha256-hash-chain",
    "note": "Integrity chain only. Does not authenticate the owner."
  }
}
```

## Review notes

- Link the executable tests and give the command to run them.
- Include a passing synthetic case and a failing one. For the example above, two line items of 3 and 4 should accept a total of 7 and reject 8.
- Record the verifier outcome and any limitations. Keep the skill in quarantine until review.

The hash placeholders are for review only. Leave the live registry and its counters unchanged when proposing a skill. At publication, use the current `chain_head` as `prev_hash` and replace the entry hash with the computed value before advancing the head. Never reuse an existing entry's hash.
