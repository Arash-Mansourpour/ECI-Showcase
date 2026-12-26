use eci_sdk_demo::{looks_sensitive, verify_sum};
fn main() {
    let claim = "2+3=5";
    if looks_sensitive(claim) { println!("REFUSED sensitive input"); return; }
    let r = verify_sum(1, 2, 3, 5);
    println!("task={} passed={} receipt_hash={:016x}", r.task_id, r.passed, r.hash);
    println!("synthetic only; revenue 0; no AGI claim");
}
