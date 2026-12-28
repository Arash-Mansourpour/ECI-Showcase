#!/usr/bin/env python3
"""ECI Verify MCP server v3 (stdio JSON-RPC, zero dependencies).

Tool: eci_verify(claim, expected?) -> exact verdict, computed values and
deterministic receipt hash. Synthetic/public arithmetic only; sensitive input
is refused by design. Revenue 0; no AGI claim. Owner: Arash Mansourpour.
"""
from __future__ import annotations

import hashlib
import json
import re
import sys
from fractions import Fraction
from typing import Any

VERSION = "3.0.0"
ALGO = "eci-exact-arithmetic-v3"
MAX_ABS = 10**15
MAX_INPUT_CHARS = 200

_TRANSLATE = str.maketrans({
    **{chr(0x06F0 + i): str(i) for i in range(10)},
    **{chr(0x0660 + i): str(i) for i in range(10)},
    "\u066b": ".",
    "\u2212": "-",
    "\u00d7": "*",
    "\u00f7": "/",
    "\uff1d": "=",
    "\uff0b": "+",
    "\uff0d": "-",
    "\uff0a": "*",
    "\uff0f": "/",
    "\uff08": "(",
    "\uff09": ")",
})
_CREDENTIAL_TERMS = (
    "password", "passcode", "api_key", "apikey", "secret",
    "bearer ", "private key", "authorization:",
)
_EMAIL_RE = re.compile(r"[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}", re.I)
_LONG_DIGITS_RE = re.compile(r"\d{16,}")


class ClaimError(Exception):
    def __init__(self, reason: str):
        super().__init__(reason)
        self.reason = reason


def normalize_text(text: Any) -> str:
    s = str(text if text is not None else "").translate(_TRANSLATE)
    return " ".join(s.split())


def sensitive_cause(normalized: str) -> str | None:
    low = normalized.lower()
    if any(term in low for term in _CREDENTIAL_TERMS):
        return "credential"
    if _EMAIL_RE.search(normalized):
        return "personal_email"
    if _LONG_DIGITS_RE.search(normalized):
        return "long_digit_sequence_card_or_account"
    return None


def rational_str(value: Fraction) -> str:
    return str(value.numerator) if value.denominator == 1 else f"{value.numerator}/{value.denominator}"


def _checked(value: Fraction) -> Fraction:
    if abs(value.numerator) > MAX_ABS or value.denominator > MAX_ABS:
        raise ClaimError("overflow")
    return value


def _tokens(src: str) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if c.isspace():
            i += 1
            continue
        if c in "+-*/()=":
            out.append((c, c))
            i += 1
            continue
        if c.isdigit() or c == ".":
            start = i
            if c == ".":
                i += 1
                if i >= n or not src[i].isdigit():
                    raise ClaimError("invalid_number")
                while i < n and src[i].isdigit():
                    i += 1
            else:
                while i < n and src[i].isdigit():
                    i += 1
                if i < n and src[i] == ".":
                    i += 1
                    if i >= n or not src[i].isdigit():
                        raise ClaimError("invalid_number")
                    while i < n and src[i].isdigit():
                        i += 1
            raw = src[start:i]
            if len(raw) > 40:
                raise ClaimError("overflow")
            out.append(("num", raw))
            continue
        raise ClaimError("unexpected_character")
    return out


def _number(raw: str) -> Fraction:
    if "." in raw:
        whole, frac = raw.split(".", 1)
        whole = whole or "0"
        if len(whole) > 15 or len(frac) > 15:
            raise ClaimError("overflow")
        return _checked(Fraction(int(whole + frac), 10 ** len(frac)))
    if len(raw) > 15:
        raise ClaimError("overflow")
    return _checked(Fraction(int(raw), 1))


class _Parser:
    def __init__(self, tokens: list[tuple[str, str]]):
        self.tokens = tokens
        self.i = 0
        self.canonical: list[str] = []

    def peek(self) -> str | None:
        return self.tokens[self.i][0] if self.i < len(self.tokens) else None

    def take(self, kind: str | None = None) -> tuple[str, str]:
        if self.i >= len(self.tokens):
            raise ClaimError("syntax_error")
        tok = self.tokens[self.i]
        if kind is not None and tok[0] != kind:
            raise ClaimError("syntax_error")
        self.i += 1
        self.canonical.append(tok[1])
        return tok

    def expr(self) -> Fraction:
        value = self.term()
        while self.peek() in ("+", "-"):
            op = self.take()[0]
            rhs = self.term()
            value = _checked(value + rhs if op == "+" else value - rhs)
        return value

    def term(self) -> Fraction:
        value = self.unary()
        while self.peek() in ("*", "/"):
            op = self.take()[0]
            rhs = self.unary()
            if op == "/" and rhs == 0:
                raise ClaimError("division_by_zero")
            value = _checked(value * rhs if op == "*" else value / rhs)
        return value

    def unary(self) -> Fraction:
        if self.peek() in ("+", "-"):
            op = self.take()[0]
            value = self.unary()
            return -value if op == "-" else value
        return self.primary()

    def primary(self) -> Fraction:
        kind = self.peek()
        if kind == "num":
            return _number(self.take("num")[1])
        if kind == "(":
            self.take("(")
            value = self.expr()
            self.take(")")
            return value
        raise ClaimError("syntax_error")


def _make_result(
    verdict: str,
    *,
    left: Fraction | None = None,
    right: Fraction | None = None,
    canonical: str | None = None,
    reason: str | None = None,
    raw_for_hash: str | None = None,
) -> dict[str, Any]:
    verified = verdict == "verified_true"
    left_s = rational_str(left) if left is not None else None
    right_s = rational_str(right) if right is not None else None
    diff_s = rational_str(left - right) if left is not None and right is not None else None
    claim_hash = None if verdict == "sensitive_refused" else hashlib.sha256(
        (canonical if canonical is not None else (raw_for_hash or "")).encode("utf-8")
    ).hexdigest()
    if verdict in ("verified_true", "verified_false"):
        payload = f"{ALGO}|parsed|{canonical}|{verdict}|{left_s}|{right_s}"
    elif verdict == "invalid_claim":
        payload = f"{ALGO}|invalid|{raw_for_hash or ''}|{reason}"
    else:
        payload = f"{ALGO}|sensitive|{reason}"
    return {
        "algo": ALGO,
        "verdict": verdict,
        "verified": verified,
        "canonical_claim": canonical,
        "left": left_s,
        "right": right_s,
        "difference": diff_s,
        "reason": reason,
        "claim_hash": claim_hash,
        "receipt": hashlib.sha256(payload.encode("utf-8")).hexdigest(),
        "synthetic_only": True,
    }


def verify_claim(claim: Any) -> dict[str, Any]:
    raw = normalize_text(claim)
    cause = sensitive_cause(raw)
    if cause is not None:
        return _make_result("sensitive_refused", reason=cause)
    if not raw:
        return _make_result("invalid_claim", reason="empty", raw_for_hash=raw)
    if len(raw) > MAX_INPUT_CHARS:
        return _make_result("invalid_claim", reason="too_long", raw_for_hash=raw)
    try:
        tokens = _tokens(raw)
        equals = sum(1 for k, _ in tokens if k == "=")
        if equals == 0:
            raise ClaimError("missing_equals")
        if equals > 1:
            raise ClaimError("multiple_equals")
        parser = _Parser(tokens)
        left = parser.expr()
        parser.take("=")
        right = parser.expr()
        if parser.peek() is not None:
            raise ClaimError("syntax_error")
        canonical = "".join(parser.canonical)
        verdict = "verified_true" if left == right else "verified_false"
        return _make_result(verdict, left=left, right=right, canonical=canonical)
    except ClaimError as exc:
        return _make_result("invalid_claim", reason=exc.reason, raw_for_hash=raw)


def verify(claim: Any, expected: Any = None) -> dict[str, Any]:
    text = normalize_text(claim)
    if "=" not in text and expected is not None and normalize_text(expected) != "":
        result = verify_claim(f"{claim} = {expected}")
    else:
        result = verify_claim(claim)
    out = {"ok": result["verdict"] != "sensitive_refused", **result}
    if result["verdict"] == "sensitive_refused":
        out["error"] = "sensitive_refused"
        out["cause"] = result["reason"]
    return out


TOOLS = [{
    "name": "eci_verify",
    "description": (
        "Verify a synthetic/public arithmetic claim exactly. Pass a full equation "
        "such as '0.1 + 0.2 = 0.3' in claim, or an expression in claim plus expected. "
        "Supports + - * /, parentheses, unary signs and decimals in both Persian and "
        "ASCII digits. Returns verdict, computed left/right values and receipt hash. "
        "Not a fact checker; sensitive input is refused."
    ),
    "inputSchema": {
        "type": "object",
        "properties": {
            "claim": {"type": "string", "description": "Full equation or left expression"},
            "expected": {"type": "string", "description": "Optional right-hand side expression"},
        },
        "required": ["claim"],
    },
}]


def handle_request(req: dict[str, Any]) -> dict[str, Any] | None:
    method, rid = req.get("method"), req.get("id")
    if method == "initialize":
        result = {
            "protocolVersion": "2024-11-05",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "eci-verify", "version": VERSION},
        }
    elif method == "tools/list":
        result = {"tools": TOOLS}
    elif method == "tools/call":
        params = req.get("params") or {}
        args = params.get("arguments") or {}
        if params.get("name") != "eci_verify":
            if rid is None:
                return None
            return {"jsonrpc": "2.0", "id": rid, "error": {"code": -32602, "message": "unknown tool"}}
        out = verify(args.get("claim", ""), args.get("expected"))
        result = {"content": [{"type": "text", "text": json.dumps(out, ensure_ascii=False)}], "isError": not out["ok"]}
    elif method == "ping":
        result = {}
    else:
        if rid is None:
            return None
        return {"jsonrpc": "2.0", "id": rid, "error": {"code": -32601, "message": "method not found"}}
    if rid is None:
        return None
    return {"jsonrpc": "2.0", "id": rid, "result": result}


def main() -> None:
    if hasattr(sys.stdin, "reconfigure"):
        sys.stdin.reconfigure(encoding="utf-8")
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    for line in sys.stdin:
        if not line.strip():
            continue
        try:
            req = json.loads(line)
        except json.JSONDecodeError:
            print(json.dumps({"jsonrpc": "2.0", "id": None, "error": {"code": -32700, "message": "parse error"}}), flush=True)
            continue
        resp = handle_request(req)
        if resp is not None:
            print(json.dumps(resp, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
