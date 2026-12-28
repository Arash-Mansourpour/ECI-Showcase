//! ECI synthetic verifier benchmark v3.
//!
//! Single-file, dependency-free Rust benchmark for an exact arithmetic claim
//! verifier over a balanced, stratified fixed-seed packet. Synthetic data only;
//! no private-core access.
//!
//! v1 never ran a verifier and published only true claims. v2 added a real
//! addition verifier and balanced labels. v3 expands to 100 tasks across 10
//! claim families (50 true / 50 false), scores a real exact-rational verifier
//! against three honest baselines, reports precision/recall/F1/MCC and a
//! robustness suite for malformed, overflow, division-by-zero, sensitive and
//! Persian-digit inputs. Labels are never part of the Task passed to verifiers.
//!
//! Run:
//!   rustc --edition 2021 -O bench.rs -o eci-bench
//!   ./eci-bench
//!   ./eci-bench --json
//!
//! Tests:
//!   rustc --edition 2021 --test bench.rs -o eci-bench-tests
//!   ./eci-bench-tests

use std::hint::black_box;
use std::time::{Duration, Instant};

const BENCH_NAME: &str = "eci-verify-benchmark-v3";
const VERIFY_ALGO: &str = "eci-exact-arithmetic-v3";
const SEED: u64 = 20261227;
const ROUNDS: usize = 1000;
const TASKS_PER_CATEGORY: usize = 10;
const CATEGORIES: [&str; 10] = [
    "addition",
    "subtraction",
    "multiplication",
    "division_exact",
    "precedence",
    "parentheses",
    "decimals",
    "unary_negative",
    "nested",
    "fractions",
];
const N_TASKS: usize = CATEGORIES.len() * TASKS_PER_CATEGORY;

/// What a verifier sees: a public claim and its category. Ground-truth labels
/// live in a separate vector and are never part of this struct.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Task {
    id: usize,
    category: &'static str,
    claim: String,
}

#[derive(Clone, Copy)]
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

fn delta(rng: &mut Rng) -> i64 {
    [1i64, 2, 3, 4, 5, 7, 9, 11][rng.below(8) as usize]
}

fn tenths_text(n: u64) -> String {
    if n % 10 == 0 {
        (n / 10).to_string()
    } else {
        format!("{}.{}", n / 10, n % 10)
    }
}

fn make_claim(category: &str, truth: bool, rng: &mut Rng) -> String {
    match category {
        "addition" => {
            let a = 10 + rng.below(990);
            let b = 10 + rng.below(990);
            let value = (a + b) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("{a} + {b} = {expected}")
        }
        "subtraction" => {
            let a = 10 + rng.below(990);
            let b = 10 + rng.below(990);
            let value = a as i64 - b as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("{a} - {b} = {expected}")
        }
        "multiplication" => {
            let a = 3 + rng.below(97);
            let b = 3 + rng.below(97);
            let value = (a * b) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("{a} * {b} = {expected}")
        }
        "division_exact" => {
            let b = 2 + rng.below(29);
            let q = 2 + rng.below(80);
            let a = b * q;
            let expected = if truth { q as i64 } else { q as i64 + delta(rng) };
            format!("{a} / {b} = {expected}")
        }
        "precedence" => {
            let a = 2 + rng.below(90);
            let b = 2 + rng.below(20);
            let c = 2 + rng.below(20);
            let value = (a + b * c) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("{a} + {b} * {c} = {expected}")
        }
        "parentheses" => {
            let a = 2 + rng.below(50);
            let b = 2 + rng.below(50);
            let c = 2 + rng.below(12);
            let value = ((a + b) * c) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("({a} + {b}) * {c} = {expected}")
        }
        "decimals" => {
            let a = 10 + rng.below(990);
            let b = 10 + rng.below(990);
            let value = (a + b) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!(
                "{} + {} = {}",
                tenths_text(a),
                tenths_text(b),
                tenths_text(expected.max(0) as u64)
            )
        }
        "unary_negative" => {
            let a = 2 + rng.below(50);
            let b = 2 + rng.below(50);
            let c = 2 + rng.below(20);
            let value = -(a as i64 * b as i64) + c as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("-{a} * {b} + {c} = {expected}")
        }
        "nested" => {
            let a = 2 + rng.below(20);
            let b = 2 + rng.below(20);
            let d = 2 + rng.below(10);
            let c = d + 1 + rng.below(10);
            let value = ((a + b) * (c - d)) as i64;
            let expected = if truth { value } else { value + delta(rng) };
            format!("(({a} + {b}) * ({c} - {d})) = {expected}")
        }
        "fractions" => {
            let a = 2 + rng.below(90);
            let b = 2 + rng.below(20);
            let c = 2 + rng.below(80);
            let d = 2 + rng.below(20);
            let num = a * d + c * b;
            let den = b * d;
            if truth {
                format!("{a} / {b} + {c} / {d} = ({num}) / ({den})")
            } else {
                format!("{a} / {b} + {c} / {d} = (({num}) / ({den})) + {}", delta(rng))
            }
        }
        _ => unreachable!("unknown category"),
    }
}

/// Build a fixed-seed packet with 10 tasks per category, 5 true and 5 false
/// in each, then Fisher-Yates shuffle with the same RNG.
fn generate_tasks(seed: u64) -> (Vec<Task>, Vec<bool>) {
    let mut rng = Rng::new(seed);
    let mut rows: Vec<(Task, bool)> = Vec::with_capacity(N_TASKS);
    for category in CATEGORIES {
        for j in 0..TASKS_PER_CATEGORY {
            let truth = j % 2 == 0;
            let claim = make_claim(category, truth, &mut rng);
            rows.push((Task { id: 0, category, claim }, truth));
        }
    }
    for i in (1..rows.len()).rev() {
        let j = rng.below((i + 1) as u64) as usize;
        rows.swap(i, j);
    }
    let mut tasks = Vec::with_capacity(N_TASKS);
    let mut labels = Vec::with_capacity(N_TASKS);
    for (mut task, truth) in rows {
        task.id = tasks.len() + 1;
        tasks.push(task);
        labels.push(truth);
    }
    (tasks, labels)
}

// ---------- exact-rational verifier under test (same rules as conformance/) ----------
const VERIFY_MAX_ABS: i128 = 1_000_000_000_000_000;
const VERIFY_MAX_INPUT_CHARS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

fn rat_gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Rat {
    fn new(mut num: i128, mut den: i128) -> Result<Rat, &'static str> {
        if den == 0 {
            return Err("division_by_zero");
        }
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = rat_gcd(num.unsigned_abs(), den as u128);
        if g > 1 {
            num /= g as i128;
            den /= g as i128;
        }
        if num.unsigned_abs() > VERIFY_MAX_ABS as u128 || den as u128 > VERIFY_MAX_ABS as u128 {
            return Err("overflow");
        }
        Ok(Rat { num, den })
    }
    fn add(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a
            .num
            .checked_mul(b.den)
            .ok_or("overflow")?
            .checked_add(b.num.checked_mul(a.den).ok_or("overflow")?)
            .ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn sub(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a
            .num
            .checked_mul(b.den)
            .ok_or("overflow")?
            .checked_sub(b.num.checked_mul(a.den).ok_or("overflow")?)
            .ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn mul(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        let n = a.num.checked_mul(b.num).ok_or("overflow")?;
        let d = a.den.checked_mul(b.den).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn div(a: Rat, b: Rat) -> Result<Rat, &'static str> {
        if b.num == 0 {
            return Err("division_by_zero");
        }
        let n = a.num.checked_mul(b.den).ok_or("overflow")?;
        let d = a.den.checked_mul(b.num).ok_or("overflow")?;
        Rat::new(n, d)
    }
    fn neg(a: Rat) -> Result<Rat, &'static str> {
        Rat::new(a.num.checked_neg().ok_or("overflow")?, a.den)
    }
}

fn verify_normalize(text: &str) -> String {
    let mapped: String = text
        .chars()
        .map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_u32('0' as u32 + (c as u32 - 0x06F0)).unwrap(),
            '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (c as u32 - 0x0660)).unwrap(),
            '\u{066B}' => '.',
            '\u{2212}' => '-',
            '\u{00D7}' => '*',
            '\u{00F7}' => '/',
            '\u{FF1D}' => '=',
            '\u{FF0B}' => '+',
            '\u{FF0D}' => '-',
            '\u{FF0A}' => '*',
            '\u{FF0F}' => '/',
            '\u{FF08}' => '(',
            '\u{FF09}' => ')',
            _ => c,
        })
        .collect();
    mapped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn looks_like_email(s: &str) -> bool {
    let b = s.as_bytes();
    for (i, &ch) in b.iter().enumerate() {
        if ch != b'@' {
            continue;
        }
        let mut left = i;
        while left > 0 && (b[left - 1].is_ascii_alphanumeric() || b"._%+-".contains(&b[left - 1])) {
            left -= 1;
        }
        if left == i {
            continue;
        }
        let mut end = i + 1;
        while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'.' || b[end] == b'-') {
            end += 1;
        }
        if let Some(pos) = b[i + 1..end].iter().rposition(|&c| c == b'.') {
            let tld = &b[i + 1 + pos + 1..end];
            if tld.len() >= 2 && tld.iter().all(|c| c.is_ascii_alphabetic()) {
                return true;
            }
        }
    }
    false
}

fn has_long_digit_run(s: &str, threshold: usize) -> bool {
    let mut run = 0usize;
    for c in s.chars() {
        if c.is_ascii_digit() {
            run += 1;
            if run >= threshold {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn verify_sensitive_cause(raw: &str) -> Option<&'static str> {
    let low = raw.to_lowercase();
    for term in [
        "password",
        "passcode",
        "api_key",
        "apikey",
        "secret",
        "bearer ",
        "private key",
        "authorization:",
    ] {
        if low.contains(term) {
            return Some("credential");
        }
    }
    if looks_like_email(raw) {
        return Some("personal_email");
    }
    if has_long_digit_run(raw, 16) {
        return Some("long_digit_sequence_card_or_account");
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum VTok {
    Num(String),
    Sym(char),
}

fn verify_tokenize(src: &str) -> Result<Vec<VTok>, &'static str> {
    let ch: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < ch.len() {
        let c = ch[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if "+-*/()=".contains(c) {
            out.push(VTok::Sym(c));
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            if c == '.' {
                i += 1;
                if i >= ch.len() || !ch[i].is_ascii_digit() {
                    return Err("invalid_number");
                }
                while i < ch.len() && ch[i].is_ascii_digit() {
                    i += 1;
                }
            } else {
                while i < ch.len() && ch[i].is_ascii_digit() {
                    i += 1;
                }
                if i < ch.len() && ch[i] == '.' {
                    i += 1;
                    if i >= ch.len() || !ch[i].is_ascii_digit() {
                        return Err("invalid_number");
                    }
                    while i < ch.len() && ch[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let raw: String = ch[start..i].iter().collect();
            if raw.len() > 40 {
                return Err("overflow");
            }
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
        if whole.len() > 15 || frac.len() > 15 {
            return Err("overflow");
        }
        let mut joined = String::with_capacity(whole.len() + frac.len());
        joined.push_str(whole);
        joined.push_str(frac);
        let n: i128 = joined.parse().map_err(|_| "overflow")?;
        let mut d: i128 = 1;
        for _ in 0..frac.len() {
            d = d.checked_mul(10).ok_or("overflow")?;
        }
        Rat::new(n, d)
    } else {
        if raw.len() > 15 {
            return Err("overflow");
        }
        let n: i128 = raw.parse().map_err(|_| "overflow")?;
        Rat::new(n, 1)
    }
}

struct VParser {
    tokens: Vec<VTok>,
    i: usize,
}

impl VParser {
    fn new(tokens: Vec<VTok>) -> Self {
        VParser { tokens, i: 0 }
    }
    fn peek(&self) -> Option<VTok> {
        self.tokens.get(self.i).cloned()
    }
    fn expr(&mut self) -> Result<Rat, &'static str> {
        let mut value = self.term()?;
        loop {
            match self.peek() {
                Some(VTok::Sym(op)) if op == '+' || op == '-' => {
                    self.i += 1;
                    let rhs = self.term()?;
                    value = if op == '+' {
                        Rat::add(value, rhs)?
                    } else {
                        Rat::sub(value, rhs)?
                    };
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
                    self.i += 1;
                    let rhs = self.unary()?;
                    value = if op == '*' {
                        Rat::mul(value, rhs)?
                    } else {
                        Rat::div(value, rhs)?
                    };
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
                    self.i += 1;
                    if op == '-' {
                        neg = !neg;
                    }
                }
                _ => break,
            }
        }
        let value = self.primary()?;
        if neg {
            Rat::neg(value)
        } else {
            Ok(value)
        }
    }
    fn primary(&mut self) -> Result<Rat, &'static str> {
        match self.peek() {
            Some(VTok::Num(raw)) => {
                self.i += 1;
                verify_parse_number(&raw)
            }
            Some(VTok::Sym('(')) => {
                self.i += 1;
                let value = self.expr()?;
                match self.peek() {
                    Some(VTok::Sym(')')) => {
                        self.i += 1;
                        Ok(value)
                    }
                    _ => Err("syntax_error"),
                }
            }
            _ => Err("syntax_error"),
        }
    }
}

fn verify_parse_claim(raw: &str) -> Result<(Rat, Rat), &'static str> {
    let tokens = verify_tokenize(raw)?;
    let eqs = tokens.iter().filter(|t| matches!(t, VTok::Sym('='))).count();
    if eqs == 0 {
        return Err("missing_equals");
    }
    if eqs > 1 {
        return Err("multiple_equals");
    }
    let mut parser = VParser::new(tokens);
    let left = parser.expr()?;
    match parser.peek() {
        Some(VTok::Sym('=')) => parser.i += 1,
        _ => return Err("syntax_error"),
    }
    let right = parser.expr()?;
    if parser.peek().is_some() {
        return Err("syntax_error");
    }
    Ok((left, right))
}

/// Returns (verdict, reason) for a full equation claim.
fn verify_decision(claim: &str) -> (&'static str, Option<&'static str>) {
    let raw = verify_normalize(claim);
    if let Some(cause) = verify_sensitive_cause(&raw) {
        return ("sensitive_refused", Some(cause));
    }
    if raw.is_empty() {
        return ("invalid_claim", Some("empty"));
    }
    if raw.chars().count() > VERIFY_MAX_INPUT_CHARS {
        return ("invalid_claim", Some("too_long"));
    }
    match verify_parse_claim(&raw) {
        Ok((left, right)) => {
            if left == right {
                ("verified_true", None)
            } else {
                ("verified_false", None)
            }
        }
        Err(reason) => ("invalid_claim", Some(reason)),
    }
}

/// Verifier under test: accepts only an exactly verified true claim.
fn verify_claim(task: &Task) -> bool {
    verify_decision(&task.claim).0 == "verified_true"
}

/// Honest baseline 1: accept every claim (50% accuracy on a balanced packet).
fn always_accept(_task: &Task) -> bool {
    true
}

/// Honest baseline 2: reject every claim (50% accuracy on a balanced packet).
fn always_reject(_task: &Task) -> bool {
    false
}

/// Honest baseline 3: the v2-style unsigned integer addition checker. It can
/// only verify simple `a + b = c` claims and fails closed on everything else.
fn integer_sum_v2(task: &Task) -> bool {
    let Some((lhs, rhs)) = task.claim.split_once('=') else {
        return false;
    };
    let Some((a, b)) = lhs.split_once('+') else {
        return false;
    };
    if b.contains('+') {
        return false;
    }
    fn parse_u64(text: &str) -> Option<u64> {
        let t = text.trim();
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        t.parse::<u64>().ok()
    }
    match (parse_u64(a), parse_u64(b), parse_u64(rhs)) {
        (Some(a), Some(b), Some(c)) => a.checked_add(b) == Some(c),
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Score {
    true_pos: usize,
    false_neg: usize,
    false_pos: usize,
    true_neg: usize,
}

impl Score {
    fn record(&mut self, truth: bool, accepted: bool) {
        match (truth, accepted) {
            (true, true) => self.true_pos += 1,
            (true, false) => self.false_neg += 1,
            (false, true) => self.false_pos += 1,
            (false, false) => self.true_neg += 1,
        }
    }
    fn total(&self) -> usize {
        self.true_pos + self.false_neg + self.false_pos + self.true_neg
    }
    fn correct(&self) -> usize {
        self.true_pos + self.true_neg
    }
    fn accuracy(&self) -> f64 {
        self.correct() as f64 / self.total().max(1) as f64
    }
    fn balanced_accuracy(&self) -> f64 {
        let positives = self.true_pos + self.false_neg;
        let negatives = self.true_neg + self.false_pos;
        if positives == 0 || negatives == 0 {
            return 0.0;
        }
        0.5 * (self.true_pos as f64 / positives as f64
            + self.true_neg as f64 / negatives as f64)
    }
    fn precision(&self) -> f64 {
        let denom = self.true_pos + self.false_pos;
        if denom == 0 {
            0.0
        } else {
            self.true_pos as f64 / denom as f64
        }
    }
    fn recall(&self) -> f64 {
        let denom = self.true_pos + self.false_neg;
        if denom == 0 {
            0.0
        } else {
            self.true_pos as f64 / denom as f64
        }
    }
    fn f1(&self) -> f64 {
        let denom = 2 * self.true_pos + self.false_pos + self.false_neg;
        if denom == 0 {
            0.0
        } else {
            (2 * self.true_pos) as f64 / denom as f64
        }
    }
    fn mcc(&self) -> f64 {
        let tp = self.true_pos as f64;
        let tn = self.true_neg as f64;
        let fp = self.false_pos as f64;
        let fn_ = self.false_neg as f64;
        let denom = ((tp + fp) * (tp + fn_) * (tn + fp) * (tn + fn_)).sqrt();
        if denom == 0.0 {
            0.0
        } else {
            (tp * tn - fp * fn_) / denom
        }
    }
}

type Verifier = fn(&Task) -> bool;
type Outcome = (&'static str, Score, Duration);

const VERIFIERS: [(&str, Verifier); 4] = [
    ("verify_claim", verify_claim),
    ("always_accept", always_accept),
    ("always_reject", always_reject),
    ("integer_sum_v2", integer_sum_v2),
];

fn evaluate(verifier: Verifier, tasks: &[Task], labels: &[bool]) -> Score {
    assert_eq!(tasks.len(), labels.len());
    let mut score = Score::default();
    for (task, &truth) in tasks.iter().zip(labels) {
        score.record(truth, verifier(task));
    }
    score
}

fn time_verifier(verifier: Verifier, tasks: &[Task], rounds: usize) -> Duration {
    let start = Instant::now();
    let call = black_box(verifier);
    let mut accepted: usize = 0;
    for _ in 0..rounds {
        for task in tasks {
            accepted += black_box(call(black_box(task))) as usize;
        }
    }
    black_box(accepted);
    start.elapsed()
}

fn category_correct(verifier: Verifier, tasks: &[Task], labels: &[bool], category: &str) -> usize {
    tasks
        .iter()
        .zip(labels)
        .filter(|(task, _)| task.category == category)
        .filter(|(task, &truth)| verifier(task) == truth)
        .count()
}

// ---------- SHA-256 (FIPS 180-4), used only to fingerprint the packet ----------
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// Canonical packet text: `id<TAB>category<TAB>claim<TAB>truth<LF>`.
fn packet_text(tasks: &[Task], labels: &[bool]) -> String {
    let mut out = String::new();
    for (task, &truth) in tasks.iter().zip(labels) {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            task.id, task.category, task.claim, truth
        ));
    }
    out
}

fn packet_hash(tasks: &[Task], labels: &[bool]) -> String {
    sha256_hex(packet_text(tasks, labels).as_bytes())
}

struct RobustnessCase {
    name: &'static str,
    claim: String,
    expected_verdict: &'static str,
    expected_reason: Option<&'static str>,
}

struct RobustnessResult {
    name: &'static str,
    verdict: &'static str,
    reason: Option<&'static str>,
    passed: bool,
}

fn robustness_cases() -> Vec<RobustnessCase> {
    vec![
        RobustnessCase { name: "exact_decimal_true", claim: "0.1 + 0.2 = 0.3".into(), expected_verdict: "verified_true", expected_reason: None },
        RobustnessCase { name: "wrong_claim_false", claim: "37 + 48 = 86".into(), expected_verdict: "verified_false", expected_reason: None },
        RobustnessCase { name: "precedence_true", claim: "2 + 3 * 4 = 14".into(), expected_verdict: "verified_true", expected_reason: None },
        RobustnessCase { name: "persian_digits_true", claim: "۳۷ + ۴۸ = ۸۵".into(), expected_verdict: "verified_true", expected_reason: None },
        RobustnessCase { name: "difference_unbounded_false", claim: "999999999999999 = -999999999999999".into(), expected_verdict: "verified_false", expected_reason: None },
        RobustnessCase { name: "division_by_zero", claim: "1 / (2 - 2) = 0".into(), expected_verdict: "invalid_claim", expected_reason: Some("division_by_zero") },
        RobustnessCase { name: "overflow_product", claim: "100000000 * 100000000 = 1".into(), expected_verdict: "invalid_claim", expected_reason: Some("overflow") },
        RobustnessCase { name: "missing_equals", claim: "37 + 48".into(), expected_verdict: "invalid_claim", expected_reason: Some("missing_equals") },
        RobustnessCase { name: "malformed_number", claim: "1..2 = 3".into(), expected_verdict: "invalid_claim", expected_reason: Some("invalid_number") },
        RobustnessCase { name: "unexpected_character", claim: "sqrt(4) = 2".into(), expected_verdict: "invalid_claim", expected_reason: Some("unexpected_character") },
        RobustnessCase { name: "sensitive_credential", claim: "my password is 37 + 48 = 85".into(), expected_verdict: "sensitive_refused", expected_reason: Some("credential") },
        RobustnessCase { name: "sensitive_long_digits", claim: "1234567890123456 + 1 = 1".into(), expected_verdict: "sensitive_refused", expected_reason: Some("long_digit_sequence_card_or_account") },
        RobustnessCase { name: "sensitive_email", claim: "user@example.com = 1".into(), expected_verdict: "sensitive_refused", expected_reason: Some("personal_email") },
        RobustnessCase { name: "too_long", claim: format!("{}1 = 1", "1 + ".repeat(60)), expected_verdict: "invalid_claim", expected_reason: Some("too_long") },
    ]
}

fn run_robustness() -> Vec<RobustnessResult> {
    robustness_cases()
        .into_iter()
        .map(|case| {
            let (verdict, reason) = verify_decision(&case.claim);
            RobustnessResult {
                name: case.name,
                verdict,
                reason,
                passed: verdict == case.expected_verdict && reason == case.expected_reason,
            }
        })
        .collect()
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_opt_reason(reason: Option<&str>) -> String {
    match reason {
        Some(r) => json_str(r),
        None => "null".into(),
    }
}

fn run_suite(tasks: &[Task], labels: &[bool]) -> Vec<Outcome> {
    VERIFIERS
        .iter()
        .map(|&(name, verifier)| {
            (
                name,
                evaluate(verifier, tasks, labels),
                time_verifier(verifier, tasks, ROUNDS),
            )
        })
        .collect()
}

fn us_per_task(elapsed: Duration, rounds: usize, tasks: usize) -> f64 {
    elapsed.as_secs_f64() * 1_000_000.0 / (rounds * tasks) as f64
}

fn print_human(tasks: &[Task], labels: &[bool], outcomes: &[Outcome], robustness: &[RobustnessResult]) {
    let true_claims = labels.iter().filter(|&&x| x).count();
    let false_claims = labels.len() - true_claims;
    let robustness_passed = robustness.iter().filter(|r| r.passed).count();
    println!("{BENCH_NAME}");
    println!(
        "algo={VERIFY_ALGO} seed={SEED} tasks={} categories={} true_claims={true_claims} false_claims={false_claims} rounds={ROUNDS}",
        tasks.len(),
        CATEGORIES.len()
    );
    println!("packet_hash={}", packet_hash(tasks, labels));
    println!();
    println!(
        "{:<16} {:>4} {:>4} {:>4} {:>4} {:>9} {:>8} {:>10} {:>8} {:>8}",
        "verifier", "TP", "FN", "FP", "TN", "correct", "accuracy", "balanced", "F1", "MCC"
    );
    for (name, score, _) in outcomes {
        println!(
            "{:<16} {:>4} {:>4} {:>4} {:>4} {:>9} {:>7.1}% {:>9.1}% {:>8.3} {:>8.3}",
            name,
            score.true_pos,
            score.false_neg,
            score.false_pos,
            score.true_neg,
            format!("{}/{}", score.correct(), score.total()),
            score.accuracy() * 100.0,
            score.balanced_accuracy() * 100.0,
            score.f1(),
            score.mcc()
        );
    }
    println!();
    println!("by category (correct/10):");
    println!("{:<18} {:>12} {:>16}", "category", "true_claims", "verify_claim");
    for category in CATEGORIES {
        let n_true = tasks
            .iter()
            .zip(labels)
            .filter(|(t, &truth)| t.category == category && truth)
            .count();
        let correct = category_correct(verify_claim, tasks, labels, category);
        println!("{:<18} {:>12} {:>16}", category, n_true, format!("{correct}/10"));
    }
    println!();
    println!("robustness suite: {robustness_passed}/{} passed", robustness.len());
    for r in robustness.iter().filter(|r| !r.passed) {
        println!("  FAILED {}: verdict={} reason={:?}", r.name, r.verdict, r.reason);
    }
    println!();
    println!("timing (local CPU only; machine-specific; {ROUNDS} rounds x {} tasks):", tasks.len());
    println!("{:<16} {:>10} {:>14} {:>14}", "verifier", "calls", "elapsed_us", "us_per_task");
    for (name, _, elapsed) in outcomes {
        println!(
            "{:<16} {:>10} {:>14.2} {:>14.4}",
            name,
            ROUNDS * tasks.len(),
            elapsed.as_secs_f64() * 1_000_000.0,
            us_per_task(*elapsed, ROUNDS, tasks.len())
        );
    }
    println!();
    println!("monetary cost per task: 0 USD (no paid service; excludes hardware and human review)");
    println!("limits: synthetic arithmetic claims only; not a general-intelligence claim; not the private ECI core.");
    println!("internal evidence weight 0 until independent reproduction.");
}

fn print_json(tasks: &[Task], labels: &[bool], outcomes: &[Outcome], robustness: &[RobustnessResult]) {
    let true_claims = labels.iter().filter(|&&x| x).count();
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"name\": \"{BENCH_NAME}\",\n"));
    out.push_str(&format!("  \"algo\": \"{VERIFY_ALGO}\",\n"));
    out.push_str(&format!("  \"seed\": {SEED},\n"));
    out.push_str(&format!("  \"n_tasks\": {},\n", tasks.len()));
    out.push_str(&format!("  \"true_claims\": {true_claims},\n"));
    out.push_str(&format!("  \"false_claims\": {},\n", labels.len() - true_claims));
    out.push_str("  \"categories\": [");
    for (i, category) in CATEGORIES.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&json_str(category));
    }
    out.push_str("],\n");
    out.push_str(&format!("  \"rounds\": {ROUNDS},\n"));
    out.push_str(&format!("  \"packet_hash\": \"{}\",\n", packet_hash(tasks, labels)));
    out.push_str("  \"packet_hash_rule\": \"sha256 of lines: id<TAB>category<TAB>claim<TAB>truth<LF>\",\n");
    out.push_str("  \"packet\": [\n");
    for (i, (task, &truth)) in tasks.iter().zip(labels).enumerate() {
        let comma = if i + 1 == tasks.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"id\": {}, \"category\": {}, \"claim\": {}, \"truth\": {truth}}}{comma}\n",
            task.id,
            json_str(task.category),
            json_str(&task.claim)
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"verifiers\": [\n");
    for (i, (name, score, elapsed)) in outcomes.iter().enumerate() {
        let comma = if i + 1 == outcomes.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"name\": \"{name}\", \"true_pos\": {}, \"false_neg\": {}, \"false_pos\": {}, \"true_neg\": {}, \"accuracy\": {:.6}, \"balanced_accuracy\": {:.6}, \"precision\": {:.6}, \"recall\": {:.6}, \"f1\": {:.6}, \"mcc\": {:.6}, \"elapsed_us\": {:.2}, \"us_per_task\": {:.4}}}{comma}\n",
            score.true_pos,
            score.false_neg,
            score.false_pos,
            score.true_neg,
            score.accuracy(),
            score.balanced_accuracy(),
            score.precision(),
            score.recall(),
            score.f1(),
            score.mcc(),
            elapsed.as_secs_f64() * 1_000_000.0,
            us_per_task(*elapsed, ROUNDS, tasks.len())
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"by_category\": [\n");
    for (i, category) in CATEGORIES.iter().enumerate() {
        let comma = if i + 1 == CATEGORIES.len() { "" } else { "," };
        let n_true = tasks
            .iter()
            .zip(labels)
            .filter(|(t, &truth)| t.category == *category && truth)
            .count();
        let real_correct = category_correct(verify_claim, tasks, labels, category);
        let baseline_correct = category_correct(integer_sum_v2, tasks, labels, category);
        out.push_str(&format!(
            "    {{\"category\": {}, \"n\": {TASKS_PER_CATEGORY}, \"true_claims\": {n_true}, \"verify_claim_correct\": {real_correct}, \"integer_sum_v2_correct\": {baseline_correct}}}{comma}\n",
            json_str(category)
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"robustness\": [\n");
    for (i, r) in robustness.iter().enumerate() {
        let comma = if i + 1 == robustness.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"case\": {}, \"verdict\": {}, \"reason\": {}, \"passed\": {}}}{comma}\n",
            json_str(r.name),
            json_str(r.verdict),
            json_opt_reason(r.reason),
            r.passed
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"monetary_cost_usd_per_task\": 0,\n");
    out.push_str("  \"cost_note\": \"No paid service is called. Timings are machine-specific; correctness counts are deterministic.\",\n");
    out.push_str("  \"status\": \"SYNTHETIC_ONLY\",\n");
    out.push_str("  \"note\": \"Internal deterministic run; external submissions 0. Internal evidence weight 0 for capability claims.\"\n");
    out.push_str("}\n");
    print!("{out}");
}

fn main() {
    let json = std::env::args().any(|arg| arg == "--json");
    let (tasks, labels) = generate_tasks(SEED);
    let outcomes = run_suite(&tasks, &labels);
    let robustness = run_robustness();
    if json {
        print_json(&tasks, &labels, &outcomes, &robustness);
    } else {
        print_human(&tasks, &labels, &outcomes, &robustness);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_is_deterministic_balanced_and_stratified() {
        let (a, la) = generate_tasks(SEED);
        let (b, lb) = generate_tasks(SEED);
        assert_eq!(a, b);
        assert_eq!(la, lb);
        assert_eq!(a.len(), N_TASKS);
        assert_eq!(N_TASKS, 100);
        assert_eq!(la.iter().filter(|&&x| x).count(), 50);
        assert_eq!(la.iter().filter(|&&x| !x).count(), 50);
        for category in CATEGORIES {
            let rows: Vec<_> = a.iter().zip(&la).filter(|(t, _)| t.category == category).collect();
            assert_eq!(rows.len(), TASKS_PER_CATEGORY, "category {category}");
            assert_eq!(rows.iter().filter(|(_, truth)| **truth).count(), 5, "category {category}");
            assert_eq!(rows.iter().filter(|(_, truth)| !**truth).count(), 5, "category {category}");
        }
        // Shuffle must move rows away from their original category order.
        assert_ne!(a[0].category, CATEGORIES[0]);
        let hash = packet_hash(&a, &la);
        assert_eq!(hash.len(), 64);
        assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn labels_match_real_verifier_for_every_task() {
        let (tasks, labels) = generate_tasks(SEED);
        for (task, &truth) in tasks.iter().zip(&labels) {
            let (verdict, reason) = verify_decision(&task.claim);
            assert_eq!(reason, None, "task {} ({})", task.id, task.claim);
            let expected = if truth { "verified_true" } else { "verified_false" };
            assert_eq!(verdict, expected, "task {} ({})", task.id, task.claim);
            assert_eq!(verify_claim(task), truth);
        }
    }

    #[test]
    fn real_verifier_scores_perfectly_on_all_metrics() {
        let (tasks, labels) = generate_tasks(SEED);
        let s = evaluate(verify_claim, &tasks, &labels);
        assert_eq!((s.true_pos, s.false_neg, s.false_pos, s.true_neg), (50, 0, 0, 50));
        assert_eq!(s.correct(), 100);
        assert_eq!(s.accuracy(), 1.0);
        assert_eq!(s.balanced_accuracy(), 1.0);
        assert_eq!(s.precision(), 1.0);
        assert_eq!(s.recall(), 1.0);
        assert_eq!(s.f1(), 1.0);
        assert_eq!(s.mcc(), 1.0);
    }

    #[test]
    fn trivial_baselines_get_exactly_half() {
        let (tasks, labels) = generate_tasks(SEED);
        let a = evaluate(always_accept, &tasks, &labels);
        assert_eq!((a.true_pos, a.false_neg, a.false_pos, a.true_neg), (50, 0, 50, 0));
        assert_eq!(a.correct(), 50);
        assert_eq!(a.accuracy(), 0.5);
        assert_eq!(a.balanced_accuracy(), 0.5);
        assert_eq!(a.mcc(), 0.0);
        let r = evaluate(always_reject, &tasks, &labels);
        assert_eq!((r.true_pos, r.false_neg, r.false_pos, r.true_neg), (0, 50, 0, 50));
        assert_eq!(r.correct(), 50);
        assert_eq!(r.accuracy(), 0.5);
        assert_eq!(r.balanced_accuracy(), 0.5);
        assert_eq!(r.mcc(), 0.0);
    }

    #[test]
    fn integer_sum_v2_baseline_is_limited_to_simple_addition() {
        let (tasks, labels) = generate_tasks(SEED);
        let s = evaluate(integer_sum_v2, &tasks, &labels);
        assert_eq!((s.true_pos, s.false_neg, s.false_pos, s.true_neg), (5, 45, 0, 50));
        assert_eq!(s.correct(), 55);
        assert!((s.accuracy() - 0.55).abs() < 1e-12);
        assert!((s.balanced_accuracy() - 0.55).abs() < 1e-12);
        assert_eq!(s.precision(), 1.0);
        assert!((s.recall() - 0.1).abs() < 1e-12);
        assert!((s.f1() - 10.0 / 55.0).abs() < 1e-12);
        assert!((s.mcc() - (250.0 / 1_187_500.0_f64.sqrt())).abs() < 1e-12);
        assert_eq!(category_correct(integer_sum_v2, &tasks, &labels, "addition"), 10);
        for category in CATEGORIES.iter().filter(|c| **c != "addition") {
            assert_eq!(category_correct(integer_sum_v2, &tasks, &labels, category), 5, "category {category}");
        }
    }

    #[test]
    fn robustness_suite_all_passed() {
        let results = run_robustness();
        assert!(results.len() >= 13);
        for r in &results {
            assert!(r.passed, "robustness case {} -> verdict={} reason={:?}", r.name, r.verdict, r.reason);
        }
    }

    #[test]
    fn verifier_is_fail_closed_for_invalid_or_sensitive_inputs() {
        for claim in [
            "1 / 0 = 0",
            "100000000 * 100000000 = 1",
            "37 + 48",
            "2 + = 3",
            "1..2 = 3",
            "sqrt(4) = 2",
            "my password is 37 + 48 = 85",
            "1234567890123456 + 1 = 1",
            "user@example.com = 1",
        ] {
            let task = Task { id: 1, category: "invalid", claim: claim.into() };
            assert!(!verify_claim(&task), "should reject {claim:?}");
        }
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
