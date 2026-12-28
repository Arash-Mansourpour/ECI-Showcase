# ECI Research Lab starter kit

This is a local, reproducible experiment protocol, not a hosted compute
service or a public discovery registry. It gives human and AI contributors
one format for a falsifiable question, baseline, dataset identity, seed,
metric, acceptance rule, result, and independent replay.

## Start an experiment

1. Copy `experiment.template.json` and fill the proposal fields.
2. Use synthetic or public data only. Private/customer/personal data and
   secrets are not accepted in this repository.
3. Pin the dataset with a SHA-256 hash before moving from `proposal` to
   `preregistered`.
4. Validate the packet:

   ```bash
   py -X utf8 research/validate_experiment.py path/to/experiment.json
   ```

5. Submit the experiment and code as a PR. Report failures and limitations.
   A merged PR gives source attribution; the validator does not certify
   scientific merit or contributor identity.
6. Only a separate reviewer who did not author the method can move a record
   to `independently_reproduced` or `accepted`. The current repository has
   no automated independent-review service.

The JSON Schema is `experiment.schema.json`. The Python validator has no
third-party dependencies and also checks status-specific evidence and
reviewer separation that JSON Schema alone cannot enforce. It does not
inspect the data file or certify the result.

## Verify a local Arena receipt

Run the policy locally and save a new report file:

```bash
node autonomy/arena.mjs --output arena-run.json autonomy/policies/exact_claim_only.mjs
py -X utf8 research/verify_local_receipt.py arena-run.json
```

The Arena receipt binds the candidate policy file hash, fixed suite hash,
metrics, and baseline summaries. Its digest detects edits to those fields.
It is self-issued, and it cannot prove a real run, a person's identity,
independent review, or scientific truth. It is not a cognitive score or
credential. `local-arena-receipt.schema.json` describes its shape.

## Contribution evidence

`contribution-receipt.schema.json` is a draft contract for a future
measurement receipt. It requires a named suite, baseline, artifact and
metrics, and separates a reproducible result from a verified identity.
No public cognitive score, externally verified receipt, or transferable
credential is issued by this starter kit. A SHA-256 hash protects the
integrity of fields; it does not prove who ran them or whether the claim is
true.

## Collective evolution gate

No candidate changes the private core. A future method may be considered
for a shadow trial only after a sealed, unseen evaluation beats a simple
baseline, an independent evaluator reproduces the result, the change has a
rollback path, and the owner explicitly approves promotion. Failed
experiments remain part of the record.
