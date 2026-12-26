//! ECI synthetic verifier benchmark v2.
//!
//! Single-file, dependency-free Rust benchmark for a synthetic arithmetic
//! claim verifier. Synthetic data only; no private-core access.
//!
//! v1 reported "caught" by counting the generator's own flags and never ran a
//! verifier. v2 fixes that: the harness generates 25 true and 25 false claims,
//! hides the labels from every verifier, and scores a real checker against two
//! trivial baselines (always accept, always reject).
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

const BENCH_NAME: &str = "eci-verify-benchmark-v2";
const SEED: u64 = 20261226;
const N_TASKS: usize = 50;
const ROUNDS: usize = 1000;

/// What a verifier is allowed to see. The ground-truth label is kept in a
/// separate vector and is never part of this struct.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Task {
    id: usize,
    claim: String,
    expected: String,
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

/// Build a fixed-seed packet with exactly 25 true and 25 false claims.
/// A true claim has expected == a + b; a false claim has a nonzero delta.
fn generate_tasks(seed: u64) -> (Vec<Task>, Vec<bool>) {
    let mut rng = Rng::new(seed);
    let mut rows: Vec<(Task, bool)> = Vec::with_capacity(N_TASKS);

    for i in 0..N_TASKS {
        let a = 10 + rng.below(990);
        let b = 10 + rng.below(990);
        let truth = i % 2 == 0;
        let expected = if truth {
            a + b
        } else {
            let deltas = [1u64, 2, 3, 4, 5, 9, 10, 11];
            let delta = deltas[rng.below(deltas.len() as u64) as usize];
            if rng.below(2) == 0 {
                a + b + delta
            } else {
                a + b - delta
            }
        };
        let task = Task {
            id: 0,
            claim: format!("{a} + {b}"),
            expected: expected.to_string(),
        };
        rows.push((task, truth));
    }

    // Fisher-Yates shuffle so true/false rows are not at predictable indices.
    for i in (1..rows.len()).rev() {
        let j = rng.below((i + 1) as u64) as usize;
        rows.swap(i, j);
    }

    let mut tasks = Vec::with_capacity(rows.len());
    let mut labels = Vec::with_capacity(rows.len());
    for (mut task, truth) in rows {
        task.id = tasks.len() + 1;
        tasks.push(task);
        labels.push(truth);
    }
    (tasks, labels)
}

fn parse_u64(text: &str) -> Option<u64> {
    let t = text.trim();
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    t.parse::<u64>().ok()
}

fn parse_add_claim(claim: &str) -> Option<(u64, u64)> {
    let (left, right) = claim.split_once('+')?;
    if right.contains('+') {
        return None;
    }
    Some((parse_u64(left)?, parse_u64(right)?))
}

/// The verifier under test. It sees only the public task fields (claim and
/// expected answer), parses them, recomputes the sum and compares. Malformed
/// claims, overflow and non-decimal input are rejected (fail closed).
fn verify_claim(task: &Task) -> bool {
    let Some((a, b)) = parse_add_claim(&task.claim) else {
        return false;
    };
    let Some(sum) = a.checked_add(b) else {
        return false;
    };
    parse_u64(&task.expected) == Some(sum)
}

/// Honest baseline 1: accept every claim. On a balanced packet it scores 50%
/// accuracy while catching zero false claims.
fn always_accept(_task: &Task) -> bool {
    true
}

/// Honest baseline 2: reject every claim. On a balanced packet it scores 50%
/// accuracy while confirming zero true claims.
fn always_reject(_task: &Task) -> bool {
    false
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
        self.correct() as f64 / self.total() as f64
    }

    /// Mean of true-positive rate and true-negative rate. With balanced
    /// labels this is 50% for both always-accept and always-reject.
    fn balanced_accuracy(&self) -> f64 {
        let positives = self.true_pos + self.false_neg;
        let negatives = self.true_neg + self.false_pos;
        if positives == 0 || negatives == 0 {
            return 0.0;
        }
        0.5 * (self.true_pos as f64 / positives as f64
            + self.true_neg as f64 / negatives as f64)
    }
}

fn evaluate(verifier: fn(&Task) -> bool, tasks: &[Task], labels: &[bool]) -> Score {
    assert_eq!(tasks.len(), labels.len());
    let mut score = Score::default();
    for (task, &truth) in tasks.iter().zip(labels) {
        score.record(truth, verifier(task));
    }
    score
}

fn time_verifier(verifier: fn(&Task) -> bool, tasks: &[Task], rounds: usize) -> Duration {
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

/// SHA-256 (FIPS 180-4), used only to fingerprint the generated packet.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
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

/// Canonical packet text: one line per task, `id<TAB>claim<TAB>expected<TAB>truth`.
fn packet_text(tasks: &[Task], labels: &[bool]) -> String {
    let mut out = String::new();
    for (task, &truth) in tasks.iter().zip(labels) {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            task.id, task.claim, task.expected, truth
        ));
    }
    out
}

fn packet_hash(tasks: &[Task], labels: &[bool]) -> String {
    sha256_hex(packet_text(tasks, labels).as_bytes())
}

type Outcome = (&'static str, Score, Duration);

fn run_suite(tasks: &[Task], labels: &[bool]) -> Vec<Outcome> {
    [
        ("verify_claim", verify_claim as fn(&Task) -> bool),
        ("always_accept", always_accept as fn(&Task) -> bool),
        ("always_reject", always_reject as fn(&Task) -> bool),
    ]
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

fn print_human(tasks: &[Task], labels: &[bool], outcomes: &[Outcome]) {
    let true_claims = labels.iter().filter(|&&x| x).count();
    let false_claims = labels.len() - true_claims;
    println!("{BENCH_NAME}");
    println!(
        "seed={SEED} tasks={} true_claims={true_claims} false_claims={false_claims} rounds={ROUNDS}",
        tasks.len()
    );
    println!("packet_hash={}", packet_hash(tasks, labels));
    println!();
    println!(
        "{:<14} {:>8} {:>8} {:>8} {:>8} {:>10} {:>9} {:>12}",
        "verifier", "true_pos", "false_neg", "false_pos", "true_neg", "correct", "accuracy", "balanced_acc"
    );
    for (name, score, _) in outcomes {
        println!(
            "{:<14} {:>8} {:>8} {:>8} {:>8} {:>10} {:>8.1}% {:>11.1}%",
            name,
            score.true_pos,
            score.false_neg,
            score.false_pos,
            score.true_neg,
            format!("{}/{}", score.correct(), score.total()),
            score.accuracy() * 100.0,
            score.balanced_accuracy() * 100.0
        );
    }
    println!();
    println!("timing (local CPU only; machine-specific; {ROUNDS} rounds x {} tasks):", tasks.len());
    println!("{:<14} {:>10} {:>14} {:>14}", "verifier", "calls", "elapsed_us", "us_per_task");
    for (name, _, elapsed) in outcomes {
        println!(
            "{:<14} {:>10} {:>14.2} {:>14.4}",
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

fn print_json(tasks: &[Task], labels: &[bool], outcomes: &[Outcome]) {
    let true_claims = labels.iter().filter(|&&x| x).count();
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"name\": \"{BENCH_NAME}\",\n"));
    out.push_str(&format!("  \"seed\": {SEED},\n"));
    out.push_str(&format!("  \"n_tasks\": {},\n", tasks.len()));
    out.push_str(&format!("  \"true_claims\": {true_claims},\n"));
    out.push_str(&format!("  \"false_claims\": {},\n", labels.len() - true_claims));
    out.push_str(&format!("  \"rounds\": {ROUNDS},\n"));
    out.push_str(&format!("  \"packet_hash\": \"{}\",\n", packet_hash(tasks, labels)));
    out.push_str("  \"packet_hash_rule\": \"sha256 of lines: id<TAB>claim<TAB>expected<TAB>truth<LF>\",\n");
    out.push_str("  \"packet\": [\n");
    for (i, (task, &truth)) in tasks.iter().zip(labels).enumerate() {
        let comma = if i + 1 == tasks.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"id\": {}, \"claim\": \"{}\", \"expected\": \"{}\", \"truth\": {truth}}}{comma}\n",
            task.id, task.claim, task.expected
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"verifiers\": [\n");
    for (i, (name, score, elapsed)) in outcomes.iter().enumerate() {
        let comma = if i + 1 == outcomes.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"name\": \"{name}\", \"true_pos\": {}, \"false_neg\": {}, \"false_pos\": {}, \"true_neg\": {}, \"accuracy\": {:.1}, \"balanced_accuracy\": {:.1}, \"elapsed_us\": {:.2}, \"us_per_task\": {:.4}}}{comma}\n",
            score.true_pos,
            score.false_neg,
            score.false_pos,
            score.true_neg,
            score.accuracy(),
            score.balanced_accuracy(),
            elapsed.as_secs_f64() * 1_000_000.0,
            us_per_task(*elapsed, ROUNDS, tasks.len())
        ));
    }
    out.push_str("  ],\n");
    out.push_str("  \"monetary_cost_usd_per_task\": 0,\n");
    out.push_str("  \"cost_note\": \"No paid service is called. Timings are machine-specific; correctness counts are deterministic.\",\n");
    out.push_str("  \"status\": \"SYNTHETIC_ONLY\",\n");
    out.push_str("  \"note\": \"Internal deterministic run; external submissions 0. Internal weight 0 for capability claims.\"\n");
    out.push_str("}\n");
    print!("{out}");
}

fn main() {
    let json = std::env::args().any(|arg| arg == "--json");
    let (tasks, labels) = generate_tasks(SEED);
    let outcomes = run_suite(&tasks, &labels);
    if json {
        print_json(&tasks, &labels, &outcomes);
    } else {
        print_human(&tasks, &labels, &outcomes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_is_deterministic_and_balanced() {
        let (a, la) = generate_tasks(SEED);
        let (b, lb) = generate_tasks(SEED);
        assert_eq!(a, b);
        assert_eq!(la, lb);
        assert_eq!(a.len(), N_TASKS);
        assert_eq!(la.iter().filter(|&&x| x).count(), N_TASKS / 2);
        assert_eq!(la.iter().filter(|&&x| !x).count(), N_TASKS / 2);
        assert_eq!(packet_hash(&a, &la), packet_hash(&b, &lb));
    }

    #[test]
    fn true_claims_hold_and_false_claims_are_off_by_a_nonzero_delta() {
        let (tasks, labels) = generate_tasks(SEED);
        for (task, &truth) in tasks.iter().zip(&labels) {
            let (a, b) = parse_add_claim(&task.claim).unwrap();
            let expected = parse_u64(&task.expected).unwrap();
            assert_eq!(truth, expected == a + b);
            if !truth {
                assert_ne!(expected, a + b);
            }
        }
    }

    #[test]
    fn real_verifier_scores_perfectly() {
        let (tasks, labels) = generate_tasks(SEED);
        let s = evaluate(verify_claim, &tasks, &labels);
        assert_eq!(s.true_pos, 25);
        assert_eq!(s.false_neg, 0);
        assert_eq!(s.false_pos, 0);
        assert_eq!(s.true_neg, 25);
        assert_eq!(s.accuracy(), 1.0);
        assert_eq!(s.balanced_accuracy(), 1.0);
    }

    #[test]
    fn always_accept_baseline_gets_only_half_and_catches_nothing() {
        let (tasks, labels) = generate_tasks(SEED);
        let s = evaluate(always_accept, &tasks, &labels);
        assert_eq!(s.true_pos, 25);
        assert_eq!(s.false_pos, 25);
        assert_eq!(s.true_neg, 0);
        assert_eq!(s.false_neg, 0);
        assert_eq!(s.correct(), 25);
        assert_eq!(s.accuracy(), 0.5);
        assert_eq!(s.balanced_accuracy(), 0.5);
    }

    #[test]
    fn always_reject_baseline_gets_only_half_and_confirms_nothing() {
        let (tasks, labels) = generate_tasks(SEED);
        let s = evaluate(always_reject, &tasks, &labels);
        assert_eq!(s.true_pos, 0);
        assert_eq!(s.false_pos, 0);
        assert_eq!(s.true_neg, 25);
        assert_eq!(s.false_neg, 25);
        assert_eq!(s.correct(), 25);
        assert_eq!(s.accuracy(), 0.5);
        assert_eq!(s.balanced_accuracy(), 0.5);
    }

    #[test]
    fn verifier_compares_against_computed_sum_not_supplied_answer() {
        let wrong = Task { id: 1, claim: "17 + 25".into(), expected: "41".into() };
        let right = Task { id: 2, claim: "17 + 25".into(), expected: "42".into() };
        assert!(!verify_claim(&wrong));
        assert!(verify_claim(&right));
    }

    #[test]
    fn whitespace_is_tolerated() {
        let t = Task { id: 1, claim: "  17+25 ".into(), expected: " 42 ".into() };
        assert!(verify_claim(&t));
    }

    #[test]
    fn malformed_and_overflowing_claims_are_refused() {
        for (claim, expected) in [
            ("17 + 25 = 42", "42"),
            ("17 + + 25", "42"),
            ("17 - 25", "-8"),
            ("abc + 25", "42"),
            ("17.0 + 25", "42"),
            ("", "42"),
            ("18446744073709551615 + 1", "18446744073709551616"),
        ] {
            let t = Task { id: 1, claim: claim.into(), expected: expected.into() };
            assert!(!verify_claim(&t), "should reject: {claim:?} vs {expected:?}");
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
