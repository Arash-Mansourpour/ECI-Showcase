// ECI exact-arithmetic claim verifier v3 (browser, Node, Cloudflare Workers).
// Zero dependencies. Synthetic/public arithmetic only; not a fact checker.
// Normative spec and cross-language fixtures: ../conformance/README.md.

export const VERSION = "3.0.0";
export const ALGO = "eci-exact-arithmetic-v3";
export const MAX_ABS = 1000000000000000n;
export const MAX_INPUT_CHARS = 200;

const CHAR_MAP = {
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
};

const CREDENTIAL_TERMS = [
  "password", "passcode", "api_key", "apikey", "secret",
  "bearer ", "private key", "authorization:",
];
const EMAIL_RE = /[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}/i;
const LONG_DIGITS_RE = /[0-9]{16,}/;

class ClaimError extends Error {
  constructor(reason) {
    super(reason);
    this.reason = reason;
  }
}

export function normalizeText(value) {
  const source = String(value ?? "");
  const out = [];
  for (const ch of source) {
    const code = ch.codePointAt(0);
    if (code >= 0x06f0 && code <= 0x06f9) out.push(String(code - 0x06f0));
    else if (code >= 0x0660 && code <= 0x0669) out.push(String(code - 0x0660));
    else out.push(CHAR_MAP[ch] ?? ch);
  }
  return out.join("").replace(/\s+/gu, " ").trim();
}

export function sensitiveCause(normalized) {
  const low = normalized.toLowerCase();
  if (CREDENTIAL_TERMS.some((term) => low.includes(term))) return "credential";
  if (EMAIL_RE.test(normalized)) return "personal_email";
  if (LONG_DIGITS_RE.test(normalized)) return "long_digit_sequence_card_or_account";
  return null;
}

function gcd(a, b) {
  let x = a < 0n ? -a : a;
  let y = b < 0n ? -b : b;
  while (y !== 0n) {
    const t = x % y;
    x = y;
    y = t;
  }
  return x;
}

function rawRat(num, den) {
  if (den === 0n) throw new ClaimError("division_by_zero");
  if (den < 0n) {
    num = -num;
    den = -den;
  }
  const g = gcd(num, den);
  if (g > 1n) {
    num /= g;
    den /= g;
  }
  return [num, den];
}

function rat(num, den) {
  const value = rawRat(num, den);
  const absNum = value[0] < 0n ? -value[0] : value[0];
  if (absNum > MAX_ABS || value[1] > MAX_ABS) throw new ClaimError("overflow");
  return value;
}

function add(a, b) {
  return rat(a[0] * b[1] + b[0] * a[1], a[1] * b[1]);
}
function sub(a, b) {
  return rat(a[0] * b[1] - b[0] * a[1], a[1] * b[1]);
}
function mul(a, b) {
  return rat(a[0] * b[0], a[1] * b[1]);
}
function div(a, b) {
  if (b[0] === 0n) throw new ClaimError("division_by_zero");
  return rat(a[0] * b[1], a[1] * b[0]);
}

export function rationalString(value) {
  return value[1] === 1n ? value[0].toString() : `${value[0]}/${value[1]}`;
}

function parseNumber(raw) {
  const parts = raw.split(".");
  if (parts.length === 2) {
    const whole = parts[0] || "0";
    const frac = parts[1];
    if (whole.length > 15 || frac.length > 15) throw new ClaimError("overflow");
    return rat(BigInt(whole + frac), 10n ** BigInt(frac.length));
  }
  if (raw.length > 15) throw new ClaimError("overflow");
  return rat(BigInt(raw), 1n);
}

function tokenize(src) {
  const out = [];
  let i = 0;
  while (i < src.length) {
    const c = src[i];
    if (/\s/.test(c)) {
      i += 1;
      continue;
    }
    if ("+-*/()=".includes(c)) {
      out.push({ kind: c, text: c });
      i += 1;
      continue;
    }
    if ((c >= "0" && c <= "9") || c === ".") {
      const start = i;
      if (c === ".") {
        i += 1;
        if (i >= src.length || src[i] < "0" || src[i] > "9") throw new ClaimError("invalid_number");
        while (i < src.length && src[i] >= "0" && src[i] <= "9") i += 1;
      } else {
        while (i < src.length && src[i] >= "0" && src[i] <= "9") i += 1;
        if (i < src.length && src[i] === ".") {
          i += 1;
          if (i >= src.length || src[i] < "0" || src[i] > "9") throw new ClaimError("invalid_number");
          while (i < src.length && src[i] >= "0" && src[i] <= "9") i += 1;
        }
      }
      const raw = src.slice(start, i);
      if (raw.length > 40) throw new ClaimError("overflow");
      out.push({ kind: "num", text: raw });
      continue;
    }
    throw new ClaimError("unexpected_character");
  }
  return out;
}

class Parser {
  constructor(tokens) {
    this.tokens = tokens;
    this.i = 0;
    this.canonical = [];
  }
  peek() {
    return this.i < this.tokens.length ? this.tokens[this.i].kind : null;
  }
  take(kind) {
    if (this.i >= this.tokens.length) throw new ClaimError("syntax_error");
    const tok = this.tokens[this.i];
    if (kind !== undefined && tok.kind !== kind) throw new ClaimError("syntax_error");
    this.i += 1;
    this.canonical.push(tok.text);
    return tok;
  }
  expr() {
    let value = this.term();
    while (this.peek() === "+" || this.peek() === "-") {
      const op = this.take().kind;
      const rhs = this.term();
      value = op === "+" ? add(value, rhs) : sub(value, rhs);
    }
    return value;
  }
  term() {
    let value = this.unary();
    while (this.peek() === "*" || this.peek() === "/") {
      const op = this.take().kind;
      const rhs = this.unary();
      value = op === "*" ? mul(value, rhs) : div(value, rhs);
    }
    return value;
  }
  unary() {
    if (this.peek() === "+" || this.peek() === "-") {
      const op = this.take().kind;
      const value = this.unary();
      return op === "-" ? [-value[0], value[1]] : value;
    }
    return this.primary();
  }
  primary() {
    if (this.peek() === "num") return parseNumber(this.take("num").text);
    if (this.peek() === "(") {
      this.take("(");
      const value = this.expr();
      this.take(")");
      return value;
    }
    throw new ClaimError("syntax_error");
  }
}

function makeResult(verdict, opts = {}) {
  const left = opts.left ?? null;
  const right = opts.right ?? null;
  const canonical = opts.canonical ?? null;
  const reason = opts.reason ?? null;
  const rawForHash = opts.rawForHash ?? "";
  const leftS = left === null ? null : rationalString(left);
  const rightS = right === null ? null : rationalString(right);
  const diffS = left === null || right === null
    ? null
    : rationalString(rawRat(left[0] * right[1] - right[0] * left[1], left[1] * right[1]));
  const parsed = verdict === "verified_true" || verdict === "verified_false";
  const claimHash = verdict === "sensitive_refused"
    ? null
    : sha256Hex(parsed ? canonical : rawForHash);
  let payload;
  if (parsed) payload = `${ALGO}|parsed|${canonical}|${verdict}|${leftS}|${rightS}`;
  else if (verdict === "invalid_claim") payload = `${ALGO}|invalid|${rawForHash}|${reason}`;
  else payload = `${ALGO}|sensitive|${reason}`;
  return {
    algo: ALGO,
    verdict,
    verified: verdict === "verified_true",
    canonical_claim: canonical,
    left: leftS,
    right: rightS,
    difference: diffS,
    reason,
    claim_hash: claimHash,
    receipt: sha256Hex(payload),
    synthetic_only: true,
  };
}

export function verifyClaim(claim) {
  const raw = normalizeText(claim);
  const cause = sensitiveCause(raw);
  if (cause !== null) return makeResult("sensitive_refused", { reason: cause });
  if (!raw) return makeResult("invalid_claim", { reason: "empty", rawForHash: raw });
  if ([...raw].length > MAX_INPUT_CHARS) {
    return makeResult("invalid_claim", { reason: "too_long", rawForHash: raw });
  }
  try {
    const tokens = tokenize(raw);
    const equals = tokens.filter((t) => t.kind === "=").length;
    if (equals === 0) throw new ClaimError("missing_equals");
    if (equals > 1) throw new ClaimError("multiple_equals");
    const parser = new Parser(tokens);
    const left = parser.expr();
    parser.take("=");
    const right = parser.expr();
    if (parser.peek() !== null) throw new ClaimError("syntax_error");
    const canonical = parser.canonical.join("");
    const verdict = left[0] === right[0] && left[1] === right[1]
      ? "verified_true"
      : "verified_false";
    return makeResult(verdict, { left, right, canonical });
  } catch (err) {
    if (err instanceof ClaimError) {
      return makeResult("invalid_claim", { reason: err.reason, rawForHash: raw });
    }
    throw err;
  }
}

export function verifyObject(obj) {
  const claim = obj?.claim ?? "";
  const expected = obj?.expected;
  const text = normalizeText(claim);
  if (!text.includes("=") && expected !== undefined && expected !== null && normalizeText(expected) !== "") {
    return verifyClaim(`${claim} = ${expected}`);
  }
  return verifyClaim(claim);
}

// Compact pure-JS SHA-256 over UTF-8. Keeps verification synchronous and
// identical in browsers, Node and edge workers without WebCrypto plumbing.
const K256 = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

function rotr(x, n) {
  return (x >>> n) | (x << (32 - n));
}

export function sha256Hex(text) {
  const data = new TextEncoder().encode(String(text));
  const bitLen = BigInt(data.length) * 8n;
  const total = Math.ceil((data.length + 9) / 64) * 64;
  const buf = new Uint8Array(total);
  buf.set(data);
  buf[data.length] = 0x80;
  for (let i = 0; i < 8; i += 1) {
    buf[total - 1 - i] = Number((bitLen >> BigInt(8 * i)) & 0xffn);
  }
  const H = new Uint32Array([
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
  ]);
  const w = new Uint32Array(64);
  for (let off = 0; off < total; off += 64) {
    for (let i = 0; i < 16; i += 1) {
      const j = off + i * 4;
      w[i] = ((buf[j] << 24) | (buf[j + 1] << 16) | (buf[j + 2] << 8) | buf[j + 3]) >>> 0;
    }
    for (let i = 16; i < 64; i += 1) {
      const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }
    let a = H[0], b = H[1], c = H[2], d = H[3];
    let e = H[4], f = H[5], g = H[6], h = H[7];
    for (let i = 0; i < 64; i += 1) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const t1 = (h + S1 + ch + K256[i] + w[i]) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const t2 = (S0 + maj) >>> 0;
      h = g; g = f; f = e; e = (d + t1) >>> 0;
      d = c; c = b; b = a; a = (t1 + t2) >>> 0;
    }
    H[0] = (H[0] + a) >>> 0;
    H[1] = (H[1] + b) >>> 0;
    H[2] = (H[2] + c) >>> 0;
    H[3] = (H[3] + d) >>> 0;
    H[4] = (H[4] + e) >>> 0;
    H[5] = (H[5] + f) >>> 0;
    H[6] = (H[6] + g) >>> 0;
    H[7] = (H[7] + h) >>> 0;
  }
  return Array.from(H, (x) => x.toString(16).padStart(8, "0")).join("");
}
