# ECI Open Protocols v1.0.0

Open, versioned schemas so independent projects can exchange cognitive
capabilities without depending on the private ECI core. Live schemas:
`GET https://eci-verify.arashmpyuyu.workers.dev/v1/discovery/protocols`

## eci-capability 1.0.0
`id, kind (reasoning|memory|planning|learning|compute|validation), tags,
cost_milli, quality_milli, valid, shard, provenance_hash`

## eci-evidence 1.0.0
`unseen_n, score_milli, baseline_milli, judge_provider, judge_model,
producer_provider, producer_model, reproducible, receipt_hash`
Promotion requires unseen_n>=20, judge different from producer in provider
and model (or a distinct human), positive delta, reproducible. Internal
evidence weight 0; drop = rollback.

## eci-memory 1.0.0
`episodic, validated_only, evidence_hash, shard, consent`
Only validated knowledge propagates; personal twin data never propagates
without consent.

## eci-learning 1.0.0
`level_L1_L5, improvement_milli, unseen_n, independent, rollback`
Engineering levels only, not consciousness claims.
