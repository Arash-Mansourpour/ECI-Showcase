"""Run from mcp-server with python -m unittest test_tools_list."""

import json
import subprocess
import sys
import unittest
from pathlib import Path


class ToolDiscoveryTests(unittest.TestCase):
    def test_discovery_over_stdio(self):
        requests = [
            {"id": 1, "method": "initialize", "params": {
                "protocolVersion": "2024-11-05", "capabilities": {},
                "clientInfo": {"name": "smoke", "version": "1"},
            }},
            {"method": "notifications/initialized"},
            {"id": 2, "method": "tools/list"},
        ]
        process = subprocess.run(
            [sys.executable, str(Path(__file__).with_name("eci_verify_server.py"))],
            input="".join(json.dumps({"jsonrpc": "2.0", **r}) + "\n" for r in requests),
            text=True, capture_output=True, timeout=10, check=True,
        )
        init, listing = [json.loads(line) for line in process.stdout.splitlines()]
        self.assertEqual([init["id"], listing["id"]], [1, 2])
        self.assertIn("tools", init["result"]["capabilities"])
        self.assertEqual(listing["jsonrpc"], "2.0")
        tools = [t for t in listing["result"]["tools"] if t["name"] == "eci_verify"]
        self.assertEqual(len(tools), 1)
        schema = tools[0]["inputSchema"]
        self.assertEqual(schema["type"], "object")
        self.assertCountEqual(schema["required"], ["claim", "expected"])
        for key in schema["required"]:
            self.assertEqual(schema["properties"][key]["type"], "string")
