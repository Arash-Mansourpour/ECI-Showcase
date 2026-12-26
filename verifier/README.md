# ECI verifier v3 (JS engine, tests, worker source)

Zero-dependency JavaScript implementation of `eci-exact-arithmetic-v3`, shared by the browser hub, Node tests and the Cloudflare Worker source.

- `eci-verifier.js`: exact rational parser/evaluator with pure-JS SHA-256. Exports `ALGO`, `VERSION`, `normalizeText`, `sensitiveCause`, `verifyObject`, `verifyClaim`. Works as browser module, Node ESM or bundled worker dependency. No network, storage or eval.
- `test.mjs`: runs all 48 conformance vectors. `node verifier/test.mjs`.
- `worker.js`: Cloudflare Workers module (`export default { fetch }`). Routes: `GET /health` (`/v1/health`), `GET /missions` (`/v1/missions`), `GET /leaderboard`, `POST /verify` (`/v1/verify`), `POST /mcp` (JSON-RPC 2024-11-05, tools `eci_verify` and `mission_list`), CORS preflight. Synthesizes nothing sensitive: credential/email/16+ digit values anywhere in the JSON body are refused with HTTP 422 `sensitive_refused` and an exact cause. Responses say `synthetic_only: true`, `external_users: 0`, `revenue: 0`.
- `test_worker.mjs`: exercises all 48 vectors through `POST /verify` plus CORS, health, missions, leaderboard, malformed/large bodies, sensitive refusal, and MCP initialize/ping/tools-list/tools-call/unknown method/notification cases. `node verifier/test_worker.mjs`.

## Worker deployment status

The worker source is deploy-ready but NOT deployed here. Deploying requires the owner's Cloudflare account (`wrangler deploy` with `eci-verify.arashmpyuyu.workers.dev` route or a new account). The previously hosted worker at that URL is legacy and stale: it accepted false claims as `verified:true`. Do not present the hosted worker as fixed until it is actually redeployed and re-probed.

## Run locally

```bash
node verifier/test.mjs
node verifier/test_worker.mjs
```

To serve the worker locally with Wrangler (if installed): `npx wrangler dev verifier/worker.js`.

Synthetic data only. No AGI claim. Revenue 0.
