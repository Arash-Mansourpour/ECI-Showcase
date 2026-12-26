// ECI verifier edge worker v3 (Cloudflare Workers module, zero dependencies).
// Deploy with wrangler from verifier/ after configuring a route; see README.md.
// Synthetic/public arithmetic only. No storage, no code execution, no secrets.

import {
  ALGO,
  VERSION,
  normalizeText,
  sensitiveCause,
  verifyObject,
} from "./eci-verifier.js";

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
  "Access-Control-Max-Age": "86400",
};

const ROUTES = ["/health", "/missions", "/verify", "/leaderboard", "/mcp"];

const MISSIONS = [
  { id: "mission-1", title: "Verifier gate", baseline: "11/20" },
  { id: "mission-2", title: "Island communication", baseline: "11/20" },
  { id: "mission-3", title: "Memory optimisation", baseline: "12/20" },
];

const TOOLS = [
  {
    name: "eci_verify",
    description:
      "Verify a synthetic/public arithmetic claim exactly. Full equation in claim, " +
      "or expression in claim plus expected. Supports + - * /, parentheses, unary " +
      "signs and decimals in Persian and ASCII digits. Not a fact checker.",
    inputSchema: {
      type: "object",
      properties: {
        claim: { type: "string", description: "Full equation such as '0.1 + 0.2 = 0.3' or left expression" },
        expected: { type: "string", description: "Optional right-hand side" },
      },
      required: ["claim"],
    },
  },
  {
    name: "mission_list",
    description: "List public synthetic missions with baselines",
    inputSchema: { type: "object", properties: {} },
  },
];

function json(body, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json; charset=utf-8", ...CORS },
  });
}

function deepSensitive(value) {
  if (typeof value === "string") return sensitiveCause(normalizeText(value));
  if (Array.isArray(value)) {
    for (const item of value) {
      const cause = deepSensitive(item);
      if (cause) return cause;
    }
  } else if (value && typeof value === "object") {
    for (const [key, item] of Object.entries(value)) {
      const keyCause = sensitiveCause(normalizeText(key));
      if (keyCause) return keyCause;
      const cause = deepSensitive(item);
      if (cause) return cause;
    }
  }
  return null;
}

async function readJson(request) {
  const text = await request.text();
  if (text.length > 16384) return { errorBody: { error: "payload_too_large" }, status: 413 };
  try {
    return { value: JSON.parse(text) };
  } catch {
    return { errorBody: { error: "invalid_json" }, status: 400 };
  }
}

function verifyPayload(body) {
  if (!body || typeof body !== "object" || Array.isArray(body)) {
    return { errorBody: { error: "invalid_body" }, status: 400 };
  }
  const cause = deepSensitive(body);
  if (cause) {
    return { errorBody: { error: "sensitive_refused", cause, synthetic_only: true }, status: 422 };
  }
  const claim = body.claim;
  if (typeof claim !== "string") {
    return { errorBody: { error: "missing:claim" }, status: 400 };
  }
  const result = verifyObject({ claim, expected: body.expected });
  if (result.verdict === "sensitive_refused") {
    return { errorBody: { error: "sensitive_refused", cause: result.reason, synthetic_only: true }, status: 422 };
  }
  return { result };
}

function mcpResult(id, result) {
  return { jsonrpc: "2.0", id: id ?? null, result };
}

function mcpError(id, code, message) {
  return { jsonrpc: "2.0", id: id ?? null, error: { code, message } };
}

function handleMcp(req) {
  if (!req || typeof req !== "object" || Array.isArray(req)) return mcpError(null, -32600, "invalid request");
  const { id, method } = req;
  const params = req.params ?? {};
  if (method === "initialize") {
    return mcpResult(id, {
      protocolVersion: "2024-11-05",
      serverInfo: { name: "eci-verify", version: VERSION },
      capabilities: { tools: {} },
    });
  }
  if (method === "ping") return mcpResult(id, {});
  if (method === "tools/list") return mcpResult(id, { tools: TOOLS });
  if (method === "tools/call") {
    const name = params.name;
    const args = params.arguments ?? {};
    if (name === "eci_verify") {
      const checked = verifyPayload(args);
      if (checked.errorBody) {
        const payload = { ok: false, ...checked.errorBody };
        return mcpResult(id, {
          content: [{ type: "text", text: JSON.stringify(payload) }],
          isError: true,
        });
      }
      return mcpResult(id, {
        content: [{ type: "text", text: JSON.stringify({ ok: true, ...checked.result }) }],
        isError: false,
      });
    }
    if (name === "mission_list") {
      return mcpResult(id, {
        content: [{ type: "text", text: JSON.stringify({ missions: MISSIONS }) }],
        isError: false,
      });
    }
    return mcpError(id, -32602, "unknown tool");
  }
  return mcpError(id, -32601, "method not found");
}

export async function fetchHandler(request) {
  const url = new URL(request.url);
  const { pathname } = url;
  if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });

  if (request.method === "GET" && (pathname === "/health" || pathname === "/v1/health")) {
    return json({
      ok: true,
      service: "eci-public-api-mcp",
      version: VERSION,
      algo: ALGO,
      synthetic_only: true,
      external_users: 0,
      revenue: 0,
    });
  }
  if (request.method === "GET" && (pathname === "/missions" || pathname === "/v1/missions")) {
    return json({ missions: MISSIONS });
  }
  if (request.method === "GET" && (pathname === "/leaderboard" || pathname === "/v1/leaderboard")) {
    return json({ entries: [], note: "verified receipts only; vanity weight 0" });
  }
  if (request.method === "POST" && (pathname === "/verify" || pathname === "/v1/verify")) {
    const parsed = await readJson(request);
    if (parsed.errorBody) return json(parsed.errorBody, parsed.status);
    const checked = verifyPayload(parsed.value);
    if (checked.errorBody) return json(checked.errorBody, checked.status);
    return json(checked.result);
  }
  if (request.method === "POST" && pathname === "/mcp") {
    const parsed = await readJson(request);
    if (parsed.errorBody) return json(parsed.errorBody, parsed.status);
    const req = parsed.value;
    if (req && typeof req === "object" && !Array.isArray(req) && req.id === undefined) {
      handleMcp(req); // JSON-RPC notification: no response body
      return new Response(null, { status: 202, headers: CORS });
    }
    return json(handleMcp(req));
  }
  return json({ error: "not_found", routes: ROUTES }, 404);
}

export default { fetch: fetchHandler };
