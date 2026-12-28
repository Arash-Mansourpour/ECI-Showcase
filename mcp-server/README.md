# ECI Verify MCP server (v3)

Stdio MCP server, Python 3 standard library only, synthetic data only.

```bash
python3 eci_verify_server.py
```

Tool `eci_verify(claim, expected?)` verifies synthetic arithmetic claims with exact `fractions.Fraction` semantics shared with `conformance/vectors.json`, `verifier/eci-verifier.js`, `verifier/worker.js` and `api/src/main.rs`:

- Full equation in `claim` (`0.1 + 0.2 = 0.3`) or left expression in `claim` plus optional right side in `expected`.
- Supports `+ - * /`, parentheses, unary signs, decimals and ASCII/Persian/Arabic digits. Bounded at `10^15`; overflow and division by zero fail closed.
- Returns `verdict` (`verified_true`, `verified_false`, `invalid_claim`), `verified`, `canonical_claim`, exact rational `left`, `right`, `difference`, `reason`, `claim_hash`, `receipt` (SHA-256) and `synthetic_only: true`.
- Sensitive input (credential terms, emails, 16+ digit runs) is refused with `error: "sensitive_refused"`, exact `cause`, and `isError: true`; it is not echoed.

Tests:

```bash
python3 test_eci_verify_server.py
```

The test suite runs all 48 conformance vectors, checks sensitive refusal behavior, and exercises a JSON-RPC stdio roundtrip (`initialize`, `tools/list`, `ping`, `tools/call`, unknown method).

Revenue 0; accepted customers 0; no AGI claim. Owner: Arash Mansourpour. The former hosted worker is legacy and pending redeploy; see [../mcp/README.md](../mcp/README.md).
