#!/usr/bin/env python3
"""ECI Verify MCP server (stdio, JSON-RPC). Synthetic data only.
Tools: eci_verify(claim, expected) -> verdict + receipt hash."""
import hashlib, json, re, sys
SENSITIVE = re.compile(r"(password|token|secret|api[_-]?key|\b\d{16}\b)", re.I)
def verify(claim, expected):
    claim, expected = str(claim)[:200], str(expected)[:50]
    if SENSITIVE.search(claim) or SENSITIVE.search(expected):
        return {"ok": False, "cause": "sensitive input refused; synthetic data only"}
    m = re.fullmatch(r"\s*(\d+)\s*\+\s*(\d+)\s*", claim)
    verdict = bool(m) and str(int(m.group(1)) + int(m.group(2))) == expected.strip()
    receipt = {"claim": claim, "expected": expected, "verdict": verdict, "synthetic_only": True}
    receipt["receipt_hash"] = hashlib.sha256(json.dumps(receipt, sort_keys=True).encode()).hexdigest()
    return {"ok": True, "receipt": receipt}
TOOLS = [{"name": "eci_verify", "description": "Verify a synthetic arithmetic claim; returns verdict and shareable receipt hash. Sensitive input refused.",
          "inputSchema": {"type": "object", "properties": {"claim": {"type": "string"}, "expected": {"type": "string"}},
                          "required": ["claim", "expected"]}}]
def main():
    for line in sys.stdin:
        if not line.strip(): continue
        req = json.loads(line); method, rid = req.get("method"), req.get("id")
        if method == "initialize":
            result = {"protocolVersion": "2024-11-05", "capabilities": {"tools": {}},
                      "serverInfo": {"name": "eci-verify", "version": "0.1.0"}}
        elif method == "tools/list":
            result = {"tools": TOOLS}
        elif method == "tools/call":
            args = req.get("params", {}).get("arguments", {})
            out = verify(args.get("claim", ""), args.get("expected", ""))
            result = {"content": [{"type": "text", "text": json.dumps(out)}], "isError": not out["ok"]}
        elif method == "ping":
            result = {}
        else:
            if rid is None: continue
            print(json.dumps({"jsonrpc": "2.0", "id": rid,
                  "error": {"code": -32601, "message": "method not found"}}), flush=True); continue
        if rid is not None:
            print(json.dumps({"jsonrpc": "2.0", "id": rid, "result": result}), flush=True)
if __name__ == "__main__":
    main()
