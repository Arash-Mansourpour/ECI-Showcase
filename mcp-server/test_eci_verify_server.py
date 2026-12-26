#!/usr/bin/env python3
"""Tests for the v3 Python MCP verifier server (synthetic arithmetic only)."""
import json
import pathlib
import subprocess
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import eci_verify_server as server  # noqa: E402

VECTORS = json.loads((HERE.parent / "conformance" / "vectors.json").read_text(encoding="utf-8"))["cases"]


class VerifierTests(unittest.TestCase):
    def test_conformance_vectors(self):
        self.assertGreaterEqual(len(VECTORS), 40)
        for case in VECTORS:
            inp = case["input"]
            with self.subTest(case=case["id"]):
                if isinstance(inp, str):
                    got = server.verify_claim(inp)
                else:
                    out = server.verify(inp.get("claim", ""), inp.get("expected"))
                    got = {k: v for k, v in out.items() if k not in ("ok", "error", "cause")}
                self.assertEqual(got, case["expected"])

    def test_sensitive_tool_call_marks_error(self):
        out = server.verify("my password is 123")
        self.assertFalse(out["ok"])
        self.assertEqual(out["error"], "sensitive_refused")
        self.assertEqual(out["cause"], "credential")
        self.assertEqual(out["verdict"], "sensitive_refused")

    def test_mcp_roundtrip_over_stdio(self):
        script = HERE / "eci_verify_server.py"
        lines = [
            {"jsonrpc": "2.0", "id": 1, "method": "initialize"},
            {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
            {"jsonrpc": "2.0", "id": 3, "method": "ping"},
            {"jsonrpc": "2.0", "id": 4, "method": "tools/call",
             "params": {"name": "eci_verify", "arguments": {"claim": "0.1 + 0.2 = 0.3"}}},
            {"jsonrpc": "2.0", "id": 5, "method": "tools/call",
             "params": {"name": "eci_verify", "arguments": {"claim": "37 + 48 = 86"}}},
            {"jsonrpc": "2.0", "id": 6, "method": "tools/call",
             "params": {"name": "eci_verify", "arguments": {"claim": "1 / 0 = 0"}}},
            {"jsonrpc": "2.0", "id": 7, "method": "tools/call",
             "params": {"name": "eci_verify", "arguments": {"claim": "my password is 123"}}},
            {"jsonrpc": "2.0", "id": 8, "method": "no_such_method"},
        ]
        stdin = "\n".join(json.dumps(x) for x in lines) + "\n"
        proc = subprocess.run(
            [sys.executable, "-X", "utf8", str(script)],
            input=stdin,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=30,
            check=True,
        )
        responses = {r["id"]: r for r in map(json.loads, proc.stdout.splitlines())}
        self.assertEqual(responses[1]["result"]["protocolVersion"], "2024-11-05")
        self.assertEqual(responses[1]["result"]["serverInfo"]["version"], "3.0.0")
        self.assertEqual(responses[2]["result"]["tools"][0]["name"], "eci_verify")
        self.assertIn("expected", responses[2]["result"]["tools"][0]["inputSchema"]["properties"])
        self.assertEqual(responses[3]["result"], {})

        def payload(rid):
            text = responses[rid]["result"]["content"][0]["text"]
            return json.loads(text)

        true_case = payload(4)
        self.assertTrue(responses[4]["result"]["isError"] is False)
        self.assertEqual(true_case["verdict"], "verified_true")
        self.assertEqual(true_case["receipt"], "51bf5dfe3ee6512979615f6a15a166d0502279af26fe49ddf483db7a91b618ac")
        false_case = payload(5)
        self.assertEqual(false_case["verdict"], "verified_false")
        self.assertEqual(false_case["difference"], "-1")
        invalid = payload(6)
        self.assertEqual(invalid["verdict"], "invalid_claim")
        self.assertEqual(invalid["reason"], "division_by_zero")
        sensitive = payload(7)
        self.assertTrue(responses[7]["result"]["isError"] is True)
        self.assertEqual(sensitive["error"], "sensitive_refused")
        self.assertEqual(responses[8]["error"]["code"], -32601)


if __name__ == "__main__":
    unittest.main(verbosity=2)
