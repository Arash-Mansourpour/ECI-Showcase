"""Run from mcp-server with python -m unittest test_sensitive_input."""

import unittest

from eci_verify_server import verify


class SensitiveInputTests(unittest.TestCase):
    def test_refusal_in_either_field_never_issues_a_receipt(self):
        for marker in ("Password", "TOKEN", "secret", "api_key", "API-KEY", "0" * 16):
            for field in ("claim", "expected"):
                with self.subTest(field=field, marker=marker):
                    data = {"claim": "1 + 2", "expected": "3"}
                    data[field] = marker
                    response = verify(**data)
                    self.assertIs(response["ok"], False)
                    self.assertIn("sensitive", response["cause"])
                    self.assertNotIn("receipt", response)

    def test_incorrect_arithmetic_still_gets_a_negative_verdict(self):
        response = verify("1 + 2", "4")
        self.assertIs(response["ok"], True)
        self.assertIs(response["receipt"]["verdict"], False)
