import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import worker from "./worker.js";
import { ALGO, VERSION } from "./eci-verifier.js";

const fixture = JSON.parse(readFileSync(new URL("../conformance/vectors.json", import.meta.url), "utf8"));

async function call(path, { method = "GET", body, headers = {} } = {}) {
  const request = new Request(`https://eci.test${path}`, {
    method,
    headers: body !== undefined ? { "Content-Type": "application/json", ...headers } : headers,
    body: body === undefined ? undefined : (typeof body === "string" ? body : JSON.stringify(body)),
  });
  const response = await worker.fetch(request);
  const text = await response.text();
  let data = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = text;
    }
  }
  return { status: response.status, data, headers: response.headers };
}

// Conformance vectors through the HTTP worker route.
let vectorCount = 0;
for (const c of fixture.cases) {
  const input = typeof c.input === "string" ? { claim: c.input } : c.input;
  const res = await call("/verify", { method: "POST", body: input });
  if (c.expected.verdict === "sensitive_refused") {
    assert.equal(res.status, 422, `vector ${c.id} status`);
    assert.equal(res.data.error, "sensitive_refused", `vector ${c.id} error`);
    assert.equal(res.data.cause, c.expected.reason, `vector ${c.id} cause`);
  } else {
    assert.equal(res.status, 200, `vector ${c.id} status`);
    assert.deepEqual(res.data, c.expected, `vector ${c.id}`);
  }
  vectorCount += 1;
}

let res = await call("/verify", { method: "OPTIONS" });
assert.equal(res.status, 204);
assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
assert.equal(res.headers.get("Access-Control-Allow-Methods"), "GET, POST, OPTIONS");

res = await call("/health");
assert.equal(res.status, 200);
assert.equal(res.data.ok, true);
assert.equal(res.data.version, VERSION);
assert.equal(res.data.algo, ALGO);
assert.equal(res.data.revenue, 0);
assert.equal(res.data.synthetic_only, true);

res = await call("/v1/health");
assert.equal(res.status, 200);

res = await call("/v1/missions");
assert.equal(res.status, 200);
assert.equal(res.data.missions.length, 3);
assert.equal(res.data.missions[0].id, "mission-1");

res = await call("/leaderboard");
assert.equal(res.status, 200);
assert.deepEqual(res.data.entries, []);

res = await call("/verify", { method: "POST", body: "{not json" });
assert.equal(res.status, 400);
assert.equal(res.data.error, "invalid_json");
res = await call("/verify", { method: "POST", body: { claim: "x".repeat(17000) } });
assert.equal(res.status, 413);
res = await call("/verify", { method: "POST", body: { claim: "" } });
assert.equal(res.status, 200);
assert.equal(res.data.verdict, "invalid_claim");
assert.equal(res.data.reason, "empty");
res = await call("/verify", { method: "POST", body: { expected: "5" } });
assert.equal(res.status, 400);
assert.equal(res.data.error, "missing:claim");
res = await call("/verify", { method: "POST", body: { claim: "37 + 48", expected: "85" } });
assert.equal(res.data.verdict, "verified_true");
res = await call("/v1/verify", { method: "POST", body: { claim: "37 + 48 = 86", extra: "my password is x" } });
assert.equal(res.status, 422);
assert.equal(res.data.cause, "credential");

// MCP JSON-RPC over POST /mcp.
res = await call("/mcp", { method: "POST", body: { jsonrpc: "2.0", id: 1, method: "initialize" } });
assert.equal(res.status, 200);
assert.equal(res.data.result.protocolVersion, "2024-11-05");
assert.equal(res.data.result.serverInfo.version, VERSION);
res = await call("/mcp", { method: "POST", body: { jsonrpc: "2.0", id: 2, method: "ping" } });
assert.deepEqual(res.data.result, {});
res = await call("/mcp", { method: "POST", body: { jsonrpc: "2.0", id: 3, method: "tools/list" } });
assert.deepEqual(res.data.result.tools.map((t) => t.name), ["eci_verify", "mission_list"]);
assert.equal(res.data.result.tools[0].inputSchema.properties.expected.type, "string");
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 4, method: "tools/call",
  params: { name: "eci_verify", arguments: { claim: "0.1 + 0.2 = 0.3" } },
} });
assert.equal(res.data.result.isError, false);
const payload = JSON.parse(res.data.result.content[0].text);
assert.equal(payload.ok, true);
assert.equal(payload.verdict, "verified_true");
assert.equal(payload.receipt, "51bf5dfe3ee6512979615f6a15a166d0502279af26fe49ddf483db7a91b618ac");
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 5, method: "tools/call",
  params: { name: "eci_verify", arguments: { claim: "37 + 48 = 86" } },
} });
assert.equal(JSON.parse(res.data.result.content[0].text).verdict, "verified_false");
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 6, method: "tools/call",
  params: { name: "eci_verify", arguments: { claim: "1 / 0 = 0" } },
} });
assert.equal(JSON.parse(res.data.result.content[0].text).verdict, "invalid_claim");
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 7, method: "tools/call",
  params: { name: "eci_verify", arguments: { claim: "my password is 37 + 48 = 85" } },
} });
assert.equal(res.data.result.isError, true);
assert.equal(JSON.parse(res.data.result.content[0].text).cause, "credential");
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 8, method: "tools/call", params: { name: "mission_list", arguments: {} },
} });
assert.equal(JSON.parse(res.data.result.content[0].text).missions.length, 3);
res = await call("/mcp", { method: "POST", body: {
  jsonrpc: "2.0", id: 9, method: "tools/call", params: { name: "nope", arguments: {} },
} });
assert.equal(res.data.error.code, -32602);
res = await call("/mcp", { method: "POST", body: { jsonrpc: "2.0", id: 10, method: "nope" } });
assert.equal(res.data.error.code, -32601);
res = await call("/mcp", { method: "POST", body: { jsonrpc: "2.0", method: "notifications/initialized" } });
assert.equal(res.status, 202);
res = await call("/missing");
assert.equal(res.status, 404);
assert.equal(res.data.error, "not_found");

console.log(`worker: ${vectorCount} conformance vectors and all HTTP/MCP route checks passed`);
