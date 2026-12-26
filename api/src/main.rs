//! ECI Public Island Federation API + MCP server. Zero dependencies.
//! Synthetic data only. Sandbox default-deny: no file/network egress
//! from submitted content, no code execution, answers are data only.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

// ---------- minimal JSON ----------
#[derive(Clone, Debug, PartialEq)]
enum J { N, B(bool), F(f64), S(String), A(Vec<J>), O(Vec<(String, J)>) }
impl J {
    fn get(&self, k: &str) -> Option<&J> {
        if let J::O(m) = self { m.iter().find(|(x, _)| x == k).map(|(_, v)| v) } else { None }
    }
    fn s(&self) -> Option<&str> { if let J::S(x) = self { Some(x) } else { None } }
    fn dump(&self) -> String {
        match self {
            J::N => "null".into(), J::B(b) => b.to_string(),
            J::F(f) => if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", *f as i64) } else { format!("{f}") },
            J::S(x) => esc(x),
            J::A(a) => format!("[{}]", a.iter().map(|v| v.dump()).collect::<Vec<_>>().join(",")),
            J::O(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("{}:{}", esc(k), v.dump())).collect::<Vec<_>>().join(",")),
        }
    }
}
fn esc(x: &str) -> String {
    let mut o = String::from("\"");
    for c in x.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"),
        '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
        c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } }
    o.push('"'); o
}
struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn val(&mut self) -> Result<J, String> {
        self.ws(); if self.i >= self.b.len() { return Err("eof".into()); }
        match self.b[self.i] {
            b'{' => { self.i += 1; let mut m = vec![]; self.ws();
                if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; return Ok(J::O(m)); }
                loop { let k = match self.val()? { J::S(s) => s, _ => return Err("key".into()) };
                    self.ws(); if self.i >= self.b.len() || self.b[self.i] != b':' { return Err("colon".into()); }
                    self.i += 1; let v = self.val()?; m.push((k, v)); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1,
                        Some(b'}') => { self.i += 1; return Ok(J::O(m)); } _ => return Err("obj".into()) } } }
            b'[' => { self.i += 1; let mut a = vec![]; self.ws();
                if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; return Ok(J::A(a)); }
                loop { a.push(self.val()?); self.ws();
                    match self.b.get(self.i) { Some(b',') => self.i += 1,
                        Some(b']') => { self.i += 1; return Ok(J::A(a)); } _ => return Err("arr".into()) } } }
            b'"' => Ok(J::S(self.string()?)),
            b't' => { self.lit("true")?; Ok(J::B(true)) }
            b'f' => { self.lit("false")?; Ok(J::B(false)) }
            b'n' => { self.lit("null")?; Ok(J::N) }
            _ => { let st = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9'|b'-'|b'+'|b'.'|b'e'|b'E') { self.i += 1; }
                std::str::from_utf8(&self.b[st..self.i]).map_err(|_| "num")?
                    .parse::<f64>().map(J::F).map_err(|_| "num".to_string()) }
        }
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(()) } else { Err("lit".into()) } }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut o = String::new();
        loop { if self.i >= self.b.len() { return Err("str".into()); }
            match self.b[self.i] { b'"' => { self.i += 1; return Ok(o); }
                b'\\' => { self.i += 1; match self.b.get(self.i) {
                    Some(b'n') => o.push('\n'), Some(b't') => o.push('\t'), Some(b'r') => o.push('\r'),
                    Some(b'u') => { let h = std::str::from_utf8(self.b.get(self.i+1..self.i+5).ok_or("u")?).map_err(|_| "u")?;
                        let n = u32::from_str_radix(h, 16).map_err(|_| "u")?;
                        o.push(char::from_u32(n).unwrap_or('\u{fffd}')); self.i += 4; }
                    Some(c) => o.push(*c as char), None => return Err("esc".into()) } self.i += 1; }
                _ => { let s = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "utf8")?;
                    let c = s.chars().next().ok_or("utf8")?; o.push(c); self.i += c.len_utf8(); } } }
    }
}
fn parse(x: &str) -> Result<J, String> { let mut p = P { b: x.as_bytes(), i: 0 }; let v = p.val()?; p.ws();
    if p.i != x.len() { Err("trailing".into()) } else { Ok(v) } }
fn obj(m: Vec<(&str, J)>) -> J { J::O(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
fn js(x: &str) -> J { J::S(x.to_string()) }

// ---------- exact arithmetic claim verifier v3 ----------
// Shared semantics with conformance/reference.py, verifier/eci-verifier.js and
// mcp-server/eci_verify_server.py. Synthetic/public arithmetic only.
const VERIFY_ALGO: &str = "eci-exact-arithmetic-v3";
const VERIFY_MAX_ABS: i128 = 1_000_000_000_000_000; // 10^15
const VERIFY_MAX_INPUT_CHARS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat { num: i128, den: i128 }

fn rat_gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 { let t = a % b; a = b; b = t; }
    a
}

impl Rat {
    fn normalize(mut num: i128, mut den: i128) -> Rat {
        if den < 0 { num = -num; den = -den; }
        let g = rat_gcd(num.unsigned_abs(), den as u128);
        if g > 1 { num /= g as i128; den /= g as i128; }
        Rat { num, den }
    }
    fn bounded(self) -> Result<Rat, &'static str> {
        if self.num.unsigned_abs() > VERIFY_MAX_ABS as u128 || self.den as u128 > VERIFY_MAX_ABS as u128 {
            Err("overflow")
        } else { Ok(self) }
    }
    fn new(num: i128, den: i128) -> Result<Rat, &'static str> {
        if den == 0 { return Err("division_by_zero"); }
        Rat::normalize(num, den).bounded()
    }
    fn add(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a.num.checked_mul(b.den).ok_or("overflow")?
            .checked_add(b.num.checked_mul(a.den).ok_or("overflow")?).ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn sub(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a.num.checked_mul(b.den).ok_or("overflow")?
            .checked_sub(b.num.checked_mul(a.den).ok_or("overflow")?).ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn mul(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a.num.checked_mul(b.num).ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn div(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        if b.num == 0 { return Err("division_by_zero"); }
        let n = a.num.checked_mul(b.den).ok_or("overflow")?;
        let d = a.den.checked_mul(b.num).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn neg(a: Rat) -> Result<Rat, &'static str> {
        Rat::new(a.num.checked_neg().ok_or("overflow")?, a.den)
    }
    fn text(&self) -> String {
        if self.den == 1 { self.num.to_string() } else { format!("{}/{}", self.num, self.den) }
    }
    fn diff_text(a: Rat, b: Rat) -> String {
        let n = a.num.checked_mul(b.den)
            .and_then(|x| b.num.checked_mul(a.den).and_then(|y| x.checked_sub(y)));
        let d = a.den.checked_mul(b.den);
        match (n, d) {
            (Some(n), Some(d)) => Rat::normalize(n, d).text(),
            _ => "overflow".into(),
        }
    }
}

fn verify_normalize(text: &str) -> String {
    let mapped: String = text.chars().map(|c| match c {
        '\u{06F0}'..='\u{06F9}' => char::from_u32('0' as u32 + (c as u32 - 0x06F0)).unwrap(),
        '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (c as u32 - 0x0660)).unwrap(),
        '\u{066B}' => '.', '\u{2212}' => '-', '\u{00D7}' => '*', '\u{00F7}' => '/',
        '\u{FF1D}' => '=', '\u{FF0B}' => '+', '\u{FF0D}' => '-', '\u{FF0A}' => '*',
        '\u{FF0F}' => '/', '\u{FF08}' => '(', '\u{FF09}' => ')', _ => c,
    }).collect();
    mapped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn looks_like_email(s: &str) -> bool {
    let b = s.as_bytes();
    for (i, &ch) in b.iter().enumerate() {
        if ch != b'@' { continue; }
        let mut left = i;
        while left > 0 && (b[left - 1].is_ascii_alphanumeric() || b"._%+-".contains(&b[left - 1])) {
            left -= 1;
        }
        if left == i { continue; }
        let mut end = i + 1;
        while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'.' || b[end] == b'-') {
            end += 1;
        }
        if let Some(pos) = b[i + 1..end].iter().rposition(|&c| c == b'.') {
            let tld = &b[i + 1 + pos + 1..end];
            if tld.len() >= 2 && tld.iter().all(|c| c.is_ascii_alphabetic()) { return true; }
        }
    }
    false
}

fn has_long_digit_run(s: &str, threshold: usize) -> bool {
    let mut run = 0usize;
    for c in s.chars() {
        if c.is_ascii_digit() {
            run += 1;
            if run >= threshold { return true; }
        } else { run = 0; }
    }
    false
}

fn verify_sensitive_cause(raw: &str) -> Option<&'static str> {
    let low = raw.to_lowercase();
    for term in ["password", "passcode", "api_key", "apikey", "secret", "bearer ",
                 "private key", "authorization:"] {
        if low.contains(term) { return Some("credential"); }
    }
    if looks_like_email(raw) { return Some("personal_email"); }
    if has_long_digit_run(raw, 16) { return Some("long_digit_sequence_card_or_account"); }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum VTok { Num(String), Sym(char) }

fn verify_tokenize(src: &str) -> Result<Vec<VTok>, &'static str> {
    let ch: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() { i += 1; continue; }
        if "+-*/()=".contains(c) { out.push(VTok::Sym(c)); i += 1; continue; }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            if c == '.' {
                i += 1;
                if i >= ch.len() || !ch[i].is_ascii_digit() { return Err("invalid_number"); }
                while i < ch.len() && ch[i].is_ascii_digit() { i += 1; }
            } else {
                while i < ch.len() && ch[i].is_ascii_digit() { i += 1; }
                if i < ch.len() && ch[i] == '.' {
                    i += 1;
                    if i >= ch.len() || !ch[i].is_ascii_digit() { return Err("invalid_number"); }
                    while i < ch.len() && ch[i].is_ascii_digit() { i += 1; }
                }
            }
            let raw: String = ch[start..i].iter().collect();
            if raw.len() > 40 { return Err("overflow"); }
            out.push(VTok::Num(raw));
            continue;
        }
        return Err("unexpected_character");
    }
    Ok(out)
}

fn verify_parse_number(raw: &str) -> Result<Rat, &'static str> {
    if let Some((whole, frac)) = raw.split_once('.') {
        let whole = if whole.is_empty() { "0" } else { whole };
        if whole.len() > 15 || frac.len() > 15 { return Err("overflow"); }
        let mut joined = String::with_capacity(whole.len() + frac.len());
        joined.push_str(whole); joined.push_str(frac);
        let n: i128 = joined.parse().map_err(|_| "overflow")?;
        let mut d: i128 = 1;
        for _ in 0..frac.len() { d = d.checked_mul(10).ok_or("overflow")?; }
        Rat::new(n, d)
    } else {
        if raw.len() > 15 { return Err("overflow"); }
        let n: i128 = raw.parse().map_err(|_| "overflow")?;
        Rat::new(n, 1)
    }
}

struct VParser { tokens: Vec<VTok>, i: usize, canonical: String }

impl VParser {
    fn new(tokens: Vec<VTok>) -> Self {
        VParser { tokens, i: 0, canonical: String::new() }
    }
    fn peek(&self) -> Option<VTok> { self.tokens.get(self.i).cloned() }
    fn expr(&mut self) -> Result<Rat, &'static str> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(VTok::Sym(op)) if op == '+' || op == '-' => {
                    self.i += 1; self.canonical.push(op);
                    let rhs = self.term()?;
                    value = if op == '+' { Rat::add(value, rhs)? } else { Rat::sub(value, rhs)? };
                }
                _ => return Ok(value),
            }
        }
    }
    fn term(&mut self) -> Result<Rat, &'static str> {
        let mut value = self.unary()?;
        loop {
            match self.peek() {
                Some(VTok::Sym(op)) if op == '*' || op == '/' => {
                    self.i += 1; self.canonical.push(op);
                    let rhs = self.unary()?;
                    value = if op == '*' { Rat::mul(value, rhs)? } else { Rat::div(value, rhs)? };
                }
                _ => return Ok(value),
            }
        }
    }
    fn unary(&mut self) -> Result<Rat, &'static str> {
        let mut neg = false;
        loop {
            match self.peek() {
                Some(VTok::Sym(op)) if op == '+' || op == '-' => {
                    self.i += 1; self.canonical.push(op);
                    if op == '-' { neg = !neg; }
                }
                _ => break,
            }
        }
        let value = self.primary()?;
        if neg { Rat::neg(value) } else { Ok(value) }
    }
    fn primary(&mut self) -> Result<Rat, &'static str> {
        match self.peek() {
            Some(VTok::Num(raw)) => {
                self.i += 1;
                self.canonical.push_str(&raw);
                verify_parse_number(&raw)
            }
            Some(VTok::Sym('(')) => {
                self.i += 1; self.canonical.push('(');
                let value = self.expr()?;
                match self.peek() {
                    Some(VTok::Sym(')')) => { self.i += 1; self.canonical.push(')'); Ok(value) }
                    _ => Err("syntax_error"),
                }
            }
            _ => Err("syntax_error"),
        }
    }
}

fn parse_claim_v3(raw: &str) -> Result<(Rat, Rat, String), &'static str> {
    let tokens = verify_tokenize(raw)?;
    let eqs = tokens.iter().filter(|t| matches!(t, VTok::Sym('='))).count();
    if eqs == 0 { return Err("missing_equals"); }
    if eqs > 1 { return Err("multiple_equals"); }
    let mut parser = VParser::new(tokens);
    let left = parser.expr()?;
    match parser.peek() {
        Some(VTok::Sym('=')) => { parser.i += 1; parser.canonical.push('='); }
        _ => return Err("syntax_error"),
    }
    let right = parser.expr()?;
    if parser.peek().is_some() { return Err("syntax_error"); }
    Ok((left, right, parser.canonical))
}

#[derive(Clone, Debug)]
struct VerifyOutcome {
    verdict: &'static str,
    verified: bool,
    canonical_claim: Option<String>,
    left: Option<String>,
    right: Option<String>,
    difference: Option<String>,
    reason: Option<&'static str>,
    claim_hash: Option<String>,
    receipt: String,
}

fn parsed_outcome(left: Rat, right: Rat, canonical: String) -> VerifyOutcome {
    let verdict = if left == right { "verified_true" } else { "verified_false" };
    let left_s = left.text();
    let right_s = right.text();
    let payload = format!("{}|parsed|{}|{}|{}|{}", VERIFY_ALGO, canonical, verdict, left_s, right_s);
    VerifyOutcome {
        verdict, verified: verdict == "verified_true",
        canonical_claim: Some(canonical.clone()), left: Some(left_s), right: Some(right_s),
        difference: Some(Rat::diff_text(left, right)), reason: None,
        claim_hash: Some(sha256(canonical.as_bytes())), receipt: sha256(payload.as_bytes()),
    }
}

fn invalid_outcome(reason: &'static str, raw: &str) -> VerifyOutcome {
    let payload = format!("{}|invalid|{}|{}", VERIFY_ALGO, raw, reason);
    VerifyOutcome {
        verdict: "invalid_claim", verified: false, canonical_claim: None, left: None, right: None,
        difference: None, reason: Some(reason), claim_hash: Some(sha256(raw.as_bytes())),
        receipt: sha256(payload.as_bytes()),
    }
}

fn sensitive_outcome(cause: &'static str) -> VerifyOutcome {
    let payload = format!("{}|sensitive|{}", VERIFY_ALGO, cause);
    VerifyOutcome {
        verdict: "sensitive_refused", verified: false, canonical_claim: None, left: None,
        right: None, difference: None, reason: Some(cause), claim_hash: None,
        receipt: sha256(payload.as_bytes()),
    }
}

fn verify_claim_v3(claim: &str) -> VerifyOutcome {
    let raw = verify_normalize(claim);
    if let Some(cause) = verify_sensitive_cause(&raw) { return sensitive_outcome(cause); }
    if raw.is_empty() { return invalid_outcome("empty", &raw); }
    if raw.chars().count() > VERIFY_MAX_INPUT_CHARS { return invalid_outcome("too_long", &raw); }
    match parse_claim_v3(&raw) {
        Ok((left, right, canonical)) => parsed_outcome(left, right, canonical),
        Err(reason) => invalid_outcome(reason, &raw),
    }
}

fn verify_object_v3(claim: &str, expected: Option<&str>) -> VerifyOutcome {
    let norm = verify_normalize(claim);
    if !norm.contains('=') {
        if let Some(exp) = expected {
            if !verify_normalize(exp).is_empty() {
                return verify_claim_v3(&format!("{claim} = {exp}"));
            }
        }
    }
    verify_claim_v3(claim)
}

fn opt_js(v: Option<&str>) -> J { v.map(js).unwrap_or(J::N) }

fn outcome_json(o: &VerifyOutcome) -> J {
    obj(vec![
        ("algo", js(VERIFY_ALGO)), ("verdict", js(o.verdict)), ("verified", J::B(o.verified)),
        ("canonical_claim", opt_js(o.canonical_claim.as_deref())),
        ("left", opt_js(o.left.as_deref())), ("right", opt_js(o.right.as_deref())),
        ("difference", opt_js(o.difference.as_deref())), ("reason", opt_js(o.reason)),
        ("claim_hash", opt_js(o.claim_hash.as_deref())), ("receipt", js(&o.receipt)),
        ("synthetic_only", J::B(true)),
    ])
}

// ---------- SHA-256 (compact, public-domain algorithm) ----------
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut m = data.to_vec(); let bits = (data.len() as u64) * 8;
    m.push(0x80); while m.len() % 64 != 56 { m.push(0); } m.extend_from_slice(&bits.to_be_bytes());
    for ch in m.chunks(64) { let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([ch[4*i], ch[4*i+1], ch[4*i+2], ch[4*i+3]]); }
        for i in 16..64 { let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1); }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 { let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let chx = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(chx).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let mj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(mj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1); d = c; c = b; b = a; a = t1.wrapping_add(t2); }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) { *x = x.wrapping_add(y); } }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// ---------- domain ----------
struct Mission { id: &'static str, cell: &'static str, seed: u64, baseline: u32 }
const MISSIONS: &[Mission] = &[
    Mission { id: "mission-001-verification", cell: "verification", seed: 20261226, baseline: 11 },
    Mission { id: "mission-002-coding", cell: "coding", seed: 20261227, baseline: 11 },
    Mission { id: "mission-003-collective", cell: "collective", seed: 20261228, baseline: 12 },
];
fn truth(m: &Mission, i: usize) -> bool {
    sha256(format!("eci-mission:{}:{}:{}", m.seed, m.id, i).as_bytes()).as_bytes()[0] % 2 == 0
}
fn sensitive(x: &str) -> Option<&'static str> {
    let normalized = verify_normalize(x);
    verify_sensitive_cause(&normalized)
}
fn scan_sensitive(j: &J) -> Option<&'static str> {
    match j { J::S(s) => sensitive(s), J::A(a) => a.iter().find_map(scan_sensitive),
        J::O(m) => m.iter().find_map(|(k, v)| sensitive(k).or_else(|| scan_sensitive(v))), _ => None }
}
#[derive(Default)]
struct State { islands: HashMap<String, J>, receipts: Vec<J>, ledger: Vec<J>,
    rate: HashMap<String, Vec<u64>>, last_hash: String }
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn err(code: u32, cause: &str) -> (u32, J) { (code, obj(vec![("error", js(cause)),
    ("cause_fa", js("علت دقیق در فیلد error آمده؛ داده مصنوعی فقط"))])) }

fn validate_card(card: &J) -> Result<String, (u32, J)> {
    if let Some(c) = scan_sensitive(card) { return Err(err(422, &format!("sensitive_refused:{c}"))); }
    let id = card.get("id").and_then(|v| v.s()).ok_or_else(|| err(400, "missing:id"))?;
    if id.len() < 3 || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
        return Err(err(400, "invalid:id_format")); }
    let fp = card.get("fingerprint").and_then(|v| v.s()).ok_or_else(|| err(400, "missing:fingerprint"))?;
    if fp.len() < 16 { return Err(err(400, "invalid:fingerprint_too_short_anti_sybil")); }
    if card.get("capabilities").is_none() { return Err(err(400, "missing:capabilities")); }
    Ok(sha256(format!("fp:{fp}").as_bytes())[..16].to_string())
}
fn missions_j() -> J { J::A(MISSIONS.iter().map(|m| obj(vec![
    ("id", js(m.id)), ("qd_cell", js(m.cell)), ("n", J::F(20.0)),
    ("baseline_correct", J::F(m.baseline as f64)), ("seed", J::F(m.seed as f64)),
    ("verifier_commit", js(&sha256(format!("verifier:{}:{}", m.seed, m.id).as_bytes()))),
    ("answer_format", js("{\"island_id\":\"...\",\"answers\":[true/false x20]}")),
    ("synthetic_only", J::B(true))])).collect()) }
fn leaderboard(st: &State) -> J {
    let mut best: HashMap<String, f64> = HashMap::new();
    for r in &st.receipts { if let (Some(i), Some(J::F(sc))) = (r.get("island_id").and_then(|v| v.s()), r.get("score")) {
        let e = best.entry(i.to_string()).or_insert(0.0); if *sc > *e { *e = *sc; } } }
    let mut rows: Vec<(String, f64)> = best.into_iter().collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    obj(vec![("basis", js("verified receipts only; stars/vanity weight 0")),
        ("external_islands", J::F(st.islands.len() as f64)),
        ("rows", J::A(rows.into_iter().map(|(i, s)| obj(vec![("island_id", js(&i)), ("best_score", J::F(s))])).collect()))])
}
fn handle(st: &mut State, method: &str, path: &str, body: &J, client: &str) -> (u32, J) {
    if std::env::var("ECI_PUBLIC_API_MCP").as_deref() == Ok("0") { return err(503, "disabled:ECI_PUBLIC_API_MCP=0"); }
    // rate limit 60/hour/client (env override for local tests)
    let limit: usize = std::env::var("ECI_API_RATE_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    let t = now(); let e = st.rate.entry(client.to_string()).or_default();
    e.retain(|x| t - x < 3600); if e.len() >= limit { return err(429, "rate_limit:60_per_hour"); } e.push(t);
    match (method, path) {
        ("GET", "/health") | ("GET", "/v1/health") => (200, obj(vec![("status", js("ok")),
            ("service", js("eci-public-federation")), ("version", js("0.1.0")),
            ("external_users", J::F(st.islands.len() as f64)), ("revenue", J::F(0.0)),
            ("synthetic_only", J::B(true))])),
        ("GET", "/v1/missions") => (200, obj(vec![("missions", missions_j())])),
        ("GET", "/v1/leaderboard") => (200, leaderboard(st)),
        ("GET", "/v1/evolution") => (200, obj(vec![("ledger", J::A(st.ledger.clone())),
            ("chain_head", js(&st.last_hash))])),
        ("POST", "/v1/islands/validate") => match validate_card(body) {
            Ok(fp) => (200, obj(vec![("valid", J::B(true)), ("fingerprint_hash", js(&fp))])),
            Err(e) => e },
        ("POST", "/v1/islands/register") => match validate_card(body) {
            Ok(fp) => { let id = body.get("id").unwrap().s().unwrap().to_string();
                if st.islands.values().any(|c| c.get("_fp").and_then(|v| v.s()) == Some(&fp))
                    && !st.islands.contains_key(&id) { return err(409, "anti_sybil:fingerprint_already_registered"); }
                let mut card = body.clone();
                if let J::O(m) = &mut card { m.push(("_fp".into(), js(&fp))); }
                st.islands.insert(id.clone(), card);
                (201, obj(vec![("registered", J::B(true)), ("island_id", js(&id)), ("fingerprint_hash", js(&fp))])) }
            Err(e) => e },
        ("POST", "/v1/verify") => { // eci_verify v3: exact synthetic arithmetic claim check
            if let Some(c) = scan_sensitive(body) { return err(422, &format!("sensitive_refused:{c}")); }
            let Some(claim) = body.get("claim").and_then(|v| v.s()) else {
                return err(400, "missing:claim");
            };
            let expected = body.get("expected").and_then(|v| v.s());
            let outcome = verify_object_v3(claim, expected);
            if outcome.verdict == "sensitive_refused" {
                return err(422, &format!("sensitive_refused:{}", outcome.reason.unwrap_or("unknown")));
            }
            (200, outcome_json(&outcome))
        }
        ("POST", "/v1/receipts/verify") => {
            let h = body.get("receipt_hash").and_then(|v| v.s()).unwrap_or("");
            let found = st.receipts.iter().find(|r| r.get("receipt_hash").and_then(|v| v.s()) == Some(h));
            match found { Some(r) => (200, obj(vec![("valid", J::B(true)), ("receipt", r.clone())])),
                None => err(404, "receipt_not_found_in_this_server_ledger") } }
        ("POST", p) if p.starts_with("/v1/missions/") && p.ends_with("/submit") => {
            let mid = &p["/v1/missions/".len()..p.len() - "/submit".len()];
            let Some(m) = MISSIONS.iter().find(|m| m.id == mid) else { return err(404, "mission_not_found"); };
            if let Some(c) = scan_sensitive(body) { return err(422, &format!("sensitive_refused:{c}")); }
            let island = body.get("island_id").and_then(|v| v.s()).unwrap_or("");
            if !st.islands.contains_key(island) { return err(403, "island_not_registered:register_first"); }
            let Some(J::A(ans)) = body.get("answers") else { return err(400, "missing:answers_array"); };
            if ans.len() != 20 || !ans.iter().all(|a| matches!(a, J::B(_))) {
                return err(400, "invalid:answers_must_be_20_booleans"); }
            let score = ans.iter().enumerate().filter(|(i, a)| matches!(a, J::B(b) if *b == truth(m, *i))).count();
            let prev = if st.last_hash.is_empty() { "genesis".to_string() } else { st.last_hash.clone() };
            let hash = sha256(format!("{prev}:{island}:{}:{score}:{}", m.id, now()).as_bytes());
            let receipt = obj(vec![("receipt_hash", js(&hash)), ("prev_hash", js(&prev)),
                ("island_id", js(island)), ("mission_id", js(m.id)), ("score", J::F(score as f64)),
                ("n", J::F(20.0)), ("baseline_correct", J::F(m.baseline as f64)),
                ("above_baseline", J::B(score as u32 > m.baseline)), ("ts", J::F(now() as f64))]);
            st.receipts.push(receipt.clone()); st.ledger.push(receipt.clone()); st.last_hash = hash;
            (201, obj(vec![("receipt", receipt)])) }
        _ => err(404, "route_not_found:see_API.md"),
    }
}

// ---------- MCP (JSON-RPC 2.0, protocol 2024-11-05) ----------
fn tools() -> J {
    let t = |n: &str, d: &str| obj(vec![("name", js(n)), ("description", js(d)),
        ("inputSchema", obj(vec![("type", js("object"))]))]);
    let verify_schema = obj(vec![
        ("type", js("object")),
        ("properties", obj(vec![
            ("claim", obj(vec![("type", js("string"))])),
            ("expected", obj(vec![("type", js("string"))])),
        ])),
        ("required", J::A(vec![js("claim")])),
    ]);
    J::A(vec![obj(vec![
            ("name", js("eci_verify")),
            ("description", js("Exact arithmetic claim verifier: full equation in claim, or expression in claim plus expected. Handles + - * /, parentheses, unary signs, decimals and Persian/ASCII digits. Synthetic/public arithmetic only; not a fact checker.")),
            ("inputSchema", verify_schema),
        ]),
        t("island_register", "Register an island card (anti-Sybil fingerprint)"),
        t("island_validate", "Validate an island card without registering"),
        t("mission_list", "List public federation missions with baselines"),
        t("mission_submit", "Submit 20 boolean answers to a mission, get hash-chained receipt"),
        t("receipt_verify", "Verify a receipt hash in the evolution ledger"),
        t("leaderboard", "Verified-receipts-only leaderboard"),
        t("evolution_log", "Public hash-chained evolution ledger")])
}
fn mcp(st: &mut State, req: &J, client: &str) -> J {
    let id = req.get("id").cloned().unwrap_or(J::N);
    let method = req.get("method").and_then(|v| v.s()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(obj(vec![]));
    let ok = |r: J| obj(vec![("jsonrpc", js("2.0")), ("id", id.clone()), ("result", r)]);
    match method {
        "initialize" => ok(obj(vec![("protocolVersion", js("2024-11-05")),
            ("capabilities", obj(vec![("tools", obj(vec![])), ("resources", obj(vec![])), ("prompts", obj(vec![]))])),
            ("serverInfo", obj(vec![("name", js("eci-public-federation")), ("version", js("0.1.0"))]))])),
        "ping" => ok(obj(vec![])),
        "tools/list" => ok(obj(vec![("tools", tools())])),
        "resources/list" => ok(obj(vec![("resources", J::A(vec![
            obj(vec![("uri", js("eci://missions")), ("name", js("Public missions")), ("mimeType", js("application/json"))]),
            obj(vec![("uri", js("eci://leaderboard")), ("name", js("Leaderboard")), ("mimeType", js("application/json"))]),
            obj(vec![("uri", js("eci://evolution")), ("name", js("Evolution ledger")), ("mimeType", js("application/json"))])]))])),
        "resources/read" => { let uri = params.get("uri").and_then(|v| v.s()).unwrap_or("");
            let (_, body) = match uri { "eci://missions" => handle(st, "GET", "/v1/missions", &obj(vec![]), client),
                "eci://leaderboard" => handle(st, "GET", "/v1/leaderboard", &obj(vec![]), client),
                "eci://evolution" => handle(st, "GET", "/v1/evolution", &obj(vec![]), client),
                _ => return obj(vec![("jsonrpc", js("2.0")), ("id", id),
                    ("error", obj(vec![("code", J::F(-32602.0)), ("message", js("unknown resource"))]))]) };
            ok(obj(vec![("contents", J::A(vec![obj(vec![("uri", js(uri)),
                ("mimeType", js("application/json")), ("text", js(&body.dump()))])]))])) }
        "prompts/list" => ok(obj(vec![("prompts", J::A(vec![obj(vec![
            ("name", js("join_federation")), ("description", js("How an island joins and competes"))])]))])),
        "prompts/get" => ok(obj(vec![("messages", J::A(vec![obj(vec![("role", js("user")),
            ("content", obj(vec![("type", js("text")), ("text", js(
                "Register your island card, list missions, submit synthetic answers, keep your receipt. Verified receipts only rank; stars weight 0."))]))])]))])),
        "tools/call" => { let name = params.get("name").and_then(|v| v.s()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(obj(vec![]));
            let (code, body) = match name {
                "eci_verify" => handle(st, "POST", "/v1/verify", &args, client),
                "island_register" => handle(st, "POST", "/v1/islands/register", &args, client),
                "island_validate" => handle(st, "POST", "/v1/islands/validate", &args, client),
                "mission_list" => handle(st, "GET", "/v1/missions", &obj(vec![]), client),
                "mission_submit" => { let mid = args.get("mission_id").and_then(|v| v.s()).unwrap_or("").to_string();
                    handle(st, "POST", &format!("/v1/missions/{mid}/submit"), &args, client) }
                "receipt_verify" => handle(st, "POST", "/v1/receipts/verify", &args, client),
                "leaderboard" => handle(st, "GET", "/v1/leaderboard", &obj(vec![]), client),
                "evolution_log" => handle(st, "GET", "/v1/evolution", &obj(vec![]), client),
                _ => return obj(vec![("jsonrpc", js("2.0")), ("id", id),
                    ("error", obj(vec![("code", J::F(-32602.0)), ("message", js("unknown tool"))]))]) };
            ok(obj(vec![("content", J::A(vec![obj(vec![("type", js("text")), ("text", js(&body.dump()))])])),
                ("isError", J::B(code >= 400))])) }
        _ => obj(vec![("jsonrpc", js("2.0")), ("id", id),
            ("error", obj(vec![("code", J::F(-32601.0)), ("message", js("method not found"))]))]),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let st = Arc::new(Mutex::new(State::default()));
    if args.iter().any(|a| a == "--mcp-stdio") {
        let stdin = std::io::stdin();
        for line in BufReader::new(stdin.lock()).lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() { continue; }
            let resp = match parse(&line) { Ok(r) => mcp(&mut st.lock().unwrap(), &r, "stdio"),
                Err(e) => obj(vec![("jsonrpc", js("2.0")), ("id", J::N),
                    ("error", obj(vec![("code", J::F(-32700.0)), ("message", js(&e))]))]) };
            println!("{}", resp.dump()); std::io::stdout().flush().ok();
        }
        return;
    }
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8787);
    let listener = TcpListener::bind(("0.0.0.0", port)).expect("bind");
    eprintln!("eci-public-federation api+mcp on :{port} (POST /mcp, GET /health)");
    for stream in listener.incoming() {
        let Ok(mut s) = stream else { continue };
        let st = Arc::clone(&st);
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            let n = s.read(&mut buf).unwrap_or(0);
            let raw = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = raw.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or(""); let body_s = parts.next().unwrap_or("");
            let mut it = head.split_whitespace();
            let method = it.next().unwrap_or("GET").to_string();
            let path = it.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
            let client = s.peer_addr().map(|a| a.ip().to_string()).unwrap_or_else(|_| "unknown".into());
            let body = parse(body_s).unwrap_or(obj(vec![]));
            let (code, resp) = if path == "/mcp" && method == "POST" {
                (200, mcp(&mut st.lock().unwrap(), &body, &client))
            } else { handle(&mut st.lock().unwrap(), &method, &path, &body, &client) };
            let payload = resp.dump();
            let _ = write!(s, "HTTP/1.1 {code} OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n{payload}", payload.len());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn card(id: &str, fp: &str) -> J { obj(vec![("id", js(id)), ("fingerprint", js(fp)),
        ("capabilities", J::A(vec![js("verification")]))]) }
    #[test] fn sha_known() { assert_eq!(sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"); }
    #[test] fn json_roundtrip() { let j = parse(r#"{"a":[1,true,"x\n"],"b":null}"#).unwrap();
        assert_eq!(parse(&j.dump()).unwrap(), j); }
    #[test] fn health_missions() { let mut st = State::default();
        assert_eq!(handle(&mut st, "GET", "/health", &obj(vec![]), "t").0, 200);
        assert_eq!(handle(&mut st, "GET", "/v1/missions", &obj(vec![]), "t").0, 200); }
    #[test] fn register_submit_receipt_leaderboard() { let mut st = State::default();
        assert_eq!(handle(&mut st, "POST", "/v1/islands/register", &card("alpha", "fp-alpha-123456789"), "t").0, 201);
        let ans = J::A((0..20).map(|i| J::B(truth(&MISSIONS[0], i))).collect());
        let (c, r) = handle(&mut st, "POST", "/v1/missions/mission-001-verification/submit",
            &obj(vec![("island_id", js("alpha")), ("answers", ans)]), "t");
        assert_eq!(c, 201); assert_eq!(r.get("receipt").unwrap().get("score"), Some(&J::F(20.0)));
        let h = r.get("receipt").unwrap().get("receipt_hash").unwrap().clone();
        assert_eq!(handle(&mut st, "POST", "/v1/receipts/verify",
            &obj(vec![("receipt_hash", h)]), "t").0, 200);
        assert_eq!(handle(&mut st, "GET", "/v1/leaderboard", &obj(vec![]), "t").0, 200); }
    #[test] fn sensitive_refused() { let mut st = State::default();
        let (c, r) = handle(&mut st, "POST", "/v1/verify",
            &obj(vec![("claim", js("my password is x"))]), "t");
        assert_eq!(c, 422); assert!(r.dump().contains("sensitive_refused:credential")); }
    #[test] fn anti_sybil() { let mut st = State::default();
        handle(&mut st, "POST", "/v1/islands/register", &card("a-one", "same-fp-1234567890"), "t");
        assert_eq!(handle(&mut st, "POST", "/v1/islands/register",
            &card("a-two", "same-fp-1234567890"), "t").0, 409); }
    #[test] fn unregistered_cannot_submit() { let mut st = State::default();
        let ans = J::A(vec![J::B(true); 20]);
        assert_eq!(handle(&mut st, "POST", "/v1/missions/mission-001-verification/submit",
            &obj(vec![("island_id", js("ghost")), ("answers", ans)]), "t").0, 403); }
    #[test] fn mcp_initialize_tools_call() { let mut st = State::default();
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#).unwrap(), "t");
        assert!(r.dump().contains("2024-11-05"));
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap(), "t");
        assert!(r.dump().contains("mission_submit"));
        let r = mcp(&mut st, &parse(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mission_list","arguments":{}}}"#).unwrap(), "t");
        assert!(r.dump().contains("mission-001")); }
    #[test] fn verify_v3_true_false_exact() {
        let r = verify_claim_v3("37 + 48 = 85");
        assert_eq!(r.verdict, "verified_true"); assert!(r.verified);
        assert_eq!(r.canonical_claim.as_deref(), Some("37+48=85"));
        assert_eq!(r.difference.as_deref(), Some("0"));
        assert_eq!(r.receipt, "904c00afb63a1e4392306e9d2a5afe34ca0eba085978f68fc1d5e85bc5f592a0");
        let r = verify_claim_v3("0.1 + 0.2 = 0.3");
        assert_eq!(r.verdict, "verified_true");
        assert_eq!(r.left.as_deref(), Some("3/10"));
        assert_eq!(r.receipt, "51bf5dfe3ee6512979615f6a15a166d0502279af26fe49ddf483db7a91b618ac");
        let r = verify_claim_v3("1 / 3 + 1 / 3 + 1 / 3 = 1");
        assert_eq!(r.verdict, "verified_true");
        let r = verify_claim_v3("37 + 48 = 86");
        assert_eq!(r.verdict, "verified_false"); assert!(!r.verified);
        assert_eq!(r.difference.as_deref(), Some("-1"));
        assert_eq!(r.receipt, "57e363649f20f699d374b6c92720ef7cdbd728f842b32682b6d681ba769b5c87");
        let r = verify_claim_v3("0.1 + 0.2 = 0.31");
        assert_eq!(r.verdict, "verified_false"); assert_eq!(r.difference.as_deref(), Some("-1/100"));
        let r = verify_claim_v3("999999999999999 = -999999999999999");
        assert_eq!(r.verdict, "verified_false");
        assert_eq!(r.difference.as_deref(), Some("1999999999999998"));
    }
    #[test] fn verify_v3_invalid_cases() {
        for (claim, reason) in [("1 / 0 = 0", "division_by_zero"), ("1 / (2 - 2) = 0", "division_by_zero"),
            ("100000000 * 100000000 = 1", "overflow"), ("0.000000001 * 0.000000001 = 0", "overflow"),
            ("37 + 48", "missing_equals"), ("1 = 1 = 1", "multiple_equals"),
            ("", "empty"), ("2 + = 3", "syntax_error"), ("() = 0", "syntax_error"),
            ("1..2 = 3", "invalid_number"), ("5. = 5", "invalid_number"),
            ("sqrt(4) = 2", "unexpected_character")] {
            let r = verify_claim_v3(claim);
            assert_eq!(r.verdict, "invalid_claim", "claim {claim}");
            assert_eq!(r.reason, Some(reason), "claim {claim}");
            assert!(!r.verified, "claim {claim}");
        }
        let long = format!("{}1 = 1", "1 + ".repeat(60));
        let r = verify_claim_v3(&long);
        assert_eq!(r.verdict, "invalid_claim"); assert_eq!(r.reason, Some("too_long"));
    }
    #[test] fn verify_v3_normalization_and_limits() {
        let r = verify_claim_v3("۳۷ + ۴۸ = ۸۵");
        assert_eq!(r.verdict, "verified_true"); assert_eq!(r.canonical_claim.as_deref(), Some("37+48=85"));
        assert_eq!(r.receipt, "904c00afb63a1e4392306e9d2a5afe34ca0eba085978f68fc1d5e85bc5f592a0");
        let r = verify_claim_v3("۲٫۵ × ۴ = ۱۰");
        assert_eq!(r.verdict, "verified_true"); assert_eq!(r.left.as_deref(), Some("10"));
        let r = verify_claim_v3("  ( 2 + 3 ) * 4 = 20  ");
        assert_eq!(r.verdict, "verified_true"); assert_eq!(r.canonical_claim.as_deref(), Some("(2+3)*4=20"));
        let r = verify_claim_v3("999999999999999 - 1 = 999999999999998");
        assert_eq!(r.verdict, "verified_true");
        let r = verify_claim_v3("0.000000000000001 * 1 = 0.000000000000001");
        assert_eq!(r.verdict, "verified_true");
        let r = verify_object_v3("37 + 48", Some("85"));
        assert_eq!(r.verdict, "verified_true");
        let r = verify_object_v3("37 + 48 = 86", Some("85"));
        assert_eq!(r.verdict, "verified_false");
    }
    #[test] fn verify_v3_sensitive_refusals() {
        for (claim, cause) in [("my password is 37 + 48 = 85", "credential"),
            ("1234567890123456 + 1 = 1", "long_digit_sequence_card_or_account"),
            ("user@example.com = 1", "personal_email")] {
            let r = verify_claim_v3(claim);
            assert_eq!(r.verdict, "sensitive_refused", "claim {claim}");
            assert_eq!(r.reason, Some(cause)); assert!(r.claim_hash.is_none());
        }
        let r = verify_claim_v3("my password is 37 + 48 = 85");
        assert_eq!(r.receipt, "370c4422faf36a38514f92f4adad273e964428faaf41cdba1bab65f2d0481ae2");
    }
    #[test] fn verify_v3_http_route_and_mcp_schema() {
        let mut st = State::default();
        let body = obj(vec![("claim", js("0.1 + 0.2 = 0.3"))]);
        let (code, resp) = handle(&mut st, "POST", "/v1/verify", &body, "t");
        assert_eq!(code, 200);
        assert_eq!(resp.get("verdict").and_then(|v| v.s()), Some("verified_true"));
        assert_eq!(resp.get("left").and_then(|v| v.s()), Some("3/10"));
        assert_eq!(resp.get("synthetic_only"), Some(&J::B(true)));
        let body = obj(vec![("claim", js("37 + 48 = 86"))]);
        let (code, resp) = handle(&mut st, "POST", "/v1/verify", &body, "t");
        assert_eq!(code, 200);
        assert_eq!(resp.get("verdict").and_then(|v| v.s()), Some("verified_false"));
        assert_eq!(resp.get("verified"), Some(&J::B(false)));
        let body = obj(vec![("claim", js("37 + 48")), ("expected", js("85"))]);
        let (code, resp) = handle(&mut st, "POST", "/v1/verify", &body, "t");
        assert_eq!(code, 200);
        assert_eq!(resp.get("verdict").and_then(|v| v.s()), Some("verified_true"));
        let body = obj(vec![("claim", js("1 / 0 = 0"))]);
        let (code, resp) = handle(&mut st, "POST", "/v1/verify", &body, "t");
        assert_eq!(code, 200);
        assert_eq!(resp.get("reason").and_then(|v| v.s()), Some("division_by_zero"));
        let body = obj(vec![("claim", js("user@example.com = 1"))]);
        let (code, resp) = handle(&mut st, "POST", "/v1/verify", &body, "t");
        assert_eq!(code, 422);
        assert!(resp.dump().contains("sensitive_refused:personal_email"));
        let body = obj(vec![("expected", js("85"))]);
        assert_eq!(handle(&mut st, "POST", "/v1/verify", &body, "t").0, 400);
        let tools = tools();
        let verify_tool = match &tools { J::A(a) => &a[0], _ => panic!("tools") };
        let props = verify_tool.get("inputSchema").and_then(|s| s.get("properties")).unwrap();
        assert!(props.get("claim").is_some() && props.get("expected").is_some());
        let call = parse(r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"eci_verify","arguments":{"claim":"0.1 + 0.2 = 0.3"}}}"#).unwrap();
        let r = mcp(&mut st, &call, "t");
        assert!(r.dump().contains("verified_true"));
        assert!(r.dump().contains("51bf5dfe3ee6512979615f6a15a166d0502279af26fe49ddf483db7a91b618ac"));
    }
    #[test] fn fuzz300() { let mut st = State::default(); let mut seed = 20261226u64;
        for _ in 0..300 { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let s = format!("{{\"x\":{},\"s\":\"{}\"}}", seed % 1000, "a".repeat((seed % 50) as usize));
            let j = parse(&s).unwrap(); let _ = handle(&mut st, "POST", "/v1/verify", &j, "fuzz");
            let _ = parse(&format!("garbage{seed}")); } }
}
