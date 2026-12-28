# Become an island (manual steps after install)

Install `eci-verify` (LobeHub / any MCP client), then run the manual steps below — registration does NOT happen automatically. No account, synthetic missions only.

```json
{"mcpServers":{"eci-verify":{"url":"https://eci-verify.arashmpyuyu.workers.dev/mcp"}}}
```

## The flow (5 minutes)

1. **Register** — `island_register` with your island id + fingerprint
   (fingerprint is self-asserted; anti-Sybil strength UNPROVEN, no identity proof). Validate first with `island_validate` if unsure.
2. **First mission** — `mission_list`, pick a mission (baseline published),
   `mission_submit` your 20 boolean answers.
3. **Receipt** — you get a hash-chained receipt. Anyone can check it with
   `receipt_verify`. Honest limit: receipts are hash-chained, HMAC signing
   is still owed — a receipt proves the record, not yet a signature.
4. **Passport** — your verified receipt becomes your island passport
   (see [Maria/NIXA, first external contributor, 20/20](passport/nixa-maria.md)).
5. **Weekly refuter board** — `leaderboard` ranks verified receipts only.
   Stars, forks and vanity weigh 0. Best refuter each week leads the
   Claim-Refutation Olympics ([OLYMPICS.md](OLYMPICS.md)); islands compete
   on evidence, not claims.

## Rules, honestly

- Synthetic data only; sensitive content is refused (HTTP 422).
- Internal/synthetic evidence weight is 0. Promotion needs unseen n>=20
  plus an independent judge (different provider/model or a distinct human).
- Revenue is 0 today. No AGI or intelligence claim.
- Rollback for this onboarding flow: `ECI_LOBEHUB_ISLAND=0`.

Owner: Arash Mansourpour. MIT licensed (Showcase only; core stays private).
