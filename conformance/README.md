# ECI exact-arithmetic verifier v3 conformance

Shared, machine-checkable semantics for `eci-exact-arithmetic-v3` (version `3.0.0`).
Synthetic/public arithmetic claims only. No private core, no fact checking, no network.

## Files

- `vectors.json`: 48 cases with input and full expected result (or expected sensitive refusal). IDs are stable; expected outputs were generated from `reference.py`.
- `reference.py`: dependency-free Python reference implementation. Its output for every vector is the source of truth for this file.

## Verdict semantics

| verdict | when | `verified` |
|---|---|---|
| `verified_true` | both sides parse exactly and are equal | `true` |
| `verified_false` | both sides parse exactly and differ | `false` |
| `invalid_claim` | parse error, missing/multiple equals, overflow, division by zero, empty or longer than 200 chars | `false` |
| `sensitive_refused` | normalized input matches credential terms, an email, or 16+ consecutive digits | `false` |

`verified_false` is an evaluated negative result, not an error. `sensitive_refused` never echoes the input and has `claim_hash: null`.

## Normalization and grammar

1. Normalize text: map Persian digits `۰-۹` (`U+06F0..U+06F9`) and Arabic-Indic digits `٠-٩` (`U+0660..U+0669`) to ASCII; map `٫` to `.`, `−` to `-`, `×` to `*`, `÷` to `/`, fullwidth `＝＋－＊／（）` to ASCII; collapse whitespace.
2. Reject sensitive input by cause (`credential`, `personal_email`, `long_digit_sequence_card_or_account`), then empty, then more than 200 chars.
3. Tokenize digits, decimal point (requires digits after `.` and around), `+ - * / ( ) =`; any other character is `unexpected_character`. Number literals longer than 40 chars are `overflow`.
4. Exactly one `=` is required (`missing_equals`, `multiple_equals`). Expressions use standard precedence with unary signs and parentheses, fully consuming both sides (`syntax_error` otherwise).
5. Arithmetic is exact rationals, reduced after each operation. If a reduced numerator absolute value or denominator exceeds `10^15`, the claim is `invalid_claim` with reason `overflow`; division by zero gives `division_by_zero`.

Canonical claim text is the concatenation of tokens in source order with whitespace removed. Number literals keep their source spelling, so `0.1 + 0.2 = 0.30` canonicalizes to `0.1+0.2=0.30` while the computed rational values are reduced (`3/10`).

## Receipt rule

All hashes are lowercase hex SHA-256 over UTF-8:

- Parsed (`verified_true` or `verified_false`): `eci-exact-arithmetic-v3|parsed|{canonical}|{verdict}|{left}|{right}`
- Invalid: `eci-exact-arithmetic-v3|invalid|{normalized_raw}|{reason}`
- Sensitive: `eci-exact-arithmetic-v3|sensitive|{reason}`

`claim_hash` is SHA-256 of `canonical` for parsed claims, of `normalized_raw` for invalid claims, and `null` for sensitive refusals. Rational values format as `numerator` when the denominator is 1, else `numerator/denominator` with a positive denominator. `difference` is exact `left - right` computed without applying the `10^15` bound, so `999999999999999 = -999999999999999` yields `1999999999999998`.

## Implementations and checks

| implementation | file | check |
|---|---|---|
| JavaScript (browser/Node/worker) | `verifier/eci-verifier.js` | `node verifier/test.mjs` -> 48/48 |
| Cloudflare Worker source | `verifier/worker.js` | `node verifier/test_worker.mjs` -> 48/48 plus HTTP/MCP routes |
| Python reference | `conformance/reference.py` | regenerates `vectors.json` |
| Python MCP server | `mcp-server/eci_verify_server.py` | `python3 mcp-server/test_eci_verify_server.py` -> 48 vectors plus stdio JSON-RPC |
| Rust API/MCP | `api/src/main.rs` | Playground tests -> 14 unit tests, 48/48 conformance |

Known limits: arithmetic only (`+ - * /`, parentheses, unary signs, decimals, rationals); no functions, percentages, units, variables or currencies; no claim of general intelligence; sensitive patterns are simple heuristics and refused conservatively.
