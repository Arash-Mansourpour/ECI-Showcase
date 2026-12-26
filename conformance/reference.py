"""Reference implementation of ECI exact-arithmetic claim verifier v3.

Synthetic data only, zero third-party dependencies. This module is the readable
reference for the cross-language conformance vectors; it is not a network
service. See README.md for the normative algorithm.
"""
from __future__ import annotations

import hashlib
import re
from fractions import Fraction
from typing import Any

VERSION = "3.0.0"
ALGO = "eci-exact-arithmetic-v3"
MAX_ABS = 10**15
MAX_INPUT_CHARS = 200

_TRANSLATE = str.maketrans({
    **{chr(0x06F0 + i): str(i) for i in range(10)},
    **{chr(0x0660 + i): str(i) for i in range(10)},
    "\u066b": ".",  # Arabic decimal separator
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
    "password",
    "passcode",
    "api_key",
    "apikey",
    "secret",
    "bearer ",
    "private key",
    "authorization:",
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
    if value.denominator == 1:
        return str(value.numerator)
    return f"{value.numerator}/{value.denominator}"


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
        value = Fraction(int(whole + frac), 10 ** len(frac))
    else:
        if len(raw) > 15:
            raise ClaimError("overflow")
        value = Fraction(int(raw), 1)
    return _checked(value)


class _Parser:
    def __init__(self, tokens: list[tuple[str, str]]):
        self.tokens = tokens
        self.i = 0
        self.canonical: list[str] = []

    def peek(self) -> str | None:
        if self.i >= len(self.tokens):
            return None
        return self.tokens[self.i][0]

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
    claim_hash = hashlib.sha256((canonical if canonical is not None else (raw_for_hash or "")).encode("utf-8")).hexdigest()
    if verdict in ("verified_true", "verified_false"):
        payload = f"{ALGO}|parsed|{canonical}|{verdict}|{left_s}|{right_s}"
        receipt = hashlib.sha256(payload.encode("utf-8")).hexdigest()
    elif verdict == "invalid_claim":
        payload = f"{ALGO}|invalid|{raw_for_hash or ''}|{reason}"
        receipt = hashlib.sha256(payload.encode("utf-8")).hexdigest()
    else:
        payload = f"{ALGO}|sensitive|{reason}"
        receipt = hashlib.sha256(payload.encode("utf-8")).hexdigest()
        claim_hash = None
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
        "receipt": receipt,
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
        eq_count = sum(1 for k, _ in tokens if k == "=")
        if eq_count == 0:
            raise ClaimError("missing_equals")
        if eq_count > 1:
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


def verify_object(obj: dict[str, Any]) -> dict[str, Any]:
    claim = obj.get("claim", "")
    expected = obj.get("expected")
    text = normalize_text(claim)
    if "=" not in text and expected is not None and normalize_text(expected) != "":
        return verify_claim(f"{claim} = {expected}")
    return verify_claim(claim)
