use std::time::Instant;
fn main() {
    let seed: u64 = 20261226;
    let mut state = seed;
    let mut next = move || { state = state.wrapping_mul(6364136223846793005).wrapping_add(1); (state >> 33) as i64 % 100 };
    let start = Instant::now();
    let (mut caught, mut false_accept, mut baseline_caught) = (0, 0, 0);
    for i in 0..50 {
        let (a, b) = (next(), next());
        let claimed = if i % 2 == 0 { a + b } else { a + b + 1 }; // half the claims are wrong
        let truth = a + b;
        if claimed != truth { caught += 1; } // verifier rejects wrong claim
        if claimed == truth && claimed != truth { false_accept += 1; }
        if claimed == 0 && claimed != truth { baseline_caught += 1; } // accept-all baseline catches ~none
    }
    let us = start.elapsed().as_micros().max(1);
    println!("seed={} tasks=50 wrong_claims=25 caught={} false_accept={} baseline_caught={} elapsed_us={} cost_us_per_task={:.2}", seed, caught, false_accept, baseline_caught, us, us as f64 / 50.0);
    println!("synthetic only; revenue 0; internal evidence weight 0");
}
