//! ECI isolated sandbox SDK demo. Synthetic data only; no private core access.
pub mod federation;

/// A verifier receipt for one synthetic task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub task_id: u64,
    pub passed: bool,
    pub hash: u64,
}

fn hash_task(task_id: u64, answer: i64) -> u64 {
    // FNV-1a style, deterministic, no external crates.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in task_id.to_le_bytes().iter().chain(answer.to_le_bytes().iter()) {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Verify a synthetic arithmetic claim: a + b == answer.
pub fn verify_sum(task_id: u64, a: i64, b: i64, answer: i64) -> Receipt {
    Receipt { task_id, passed: a + b == answer, hash: hash_task(task_id, answer) }
}

/// Refuse sensitive-looking input by design.
pub fn looks_sensitive(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    ["password", "secret", "api_key", "token", "private key"].iter().any(|k| t.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn correct_sum_passes() { assert!(verify_sum(1, 2, 3, 5).passed); }
    #[test]
    fn wrong_sum_fails() { assert!(!verify_sum(1, 2, 3, 6).passed); }
    #[test]
    fn hash_is_deterministic() { assert_eq!(verify_sum(7, 1, 1, 2).hash, verify_sum(7, 1, 1, 2).hash); }
    #[test]
    fn sensitive_refused() { assert!(looks_sensitive("my password is x")); assert!(!looks_sensitive("2+3=5")); }
}
