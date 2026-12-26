use eci_sdk_demo::federation::{baseline_correct, evolution_round,
    leaderboard, mission_claims, score};
use eci_sdk_demo::{looks_sensitive, verify_sum};
fn main() {
    let claim = "2+3=5";
    if looks_sensitive(claim) { println!("REFUSED sensitive input"); return; }
    let r = verify_sum(1, 2, 3, 5);
    println!("task={} passed={} receipt_hash={:016x}", r.task_id, r.passed, r.hash);
    // Federation demo: mission-001, baseline 11/20.
    let perfect: Vec<u8> = mission_claims(20261226, 20).iter()
        .map(|c| if c.claimed_sum == c.a + c.b { 1 } else { 0 })
        .collect();
    let alpha = score(20261226, &perfect).unwrap();
    let beta = score(20261226, &vec![1u8; 20]).unwrap();
    println!("mission-001 baseline={}/20 alpha={}/20 beta={}/20",
             baseline_correct(20261226, 20), alpha, beta);
    let (winner, prune, recombine) = evolution_round(&[
        ("alpha-1".to_string(), alpha as f64 / 20.0),
        ("beta-1".to_string(), beta as f64 / 20.0)]).unwrap();
    println!("evolution winner={} prune={:?} recombine={:?}",
             winner, prune, recombine);
    println!("leaderboard={:?}", leaderboard(&[
        ("alpha-1".to_string(), alpha, alpha > 11),
        ("beta-1".to_string(), beta, beta > 11)]));
    println!("synthetic only; external islands 0; revenue 0; no AGI claim");
}
