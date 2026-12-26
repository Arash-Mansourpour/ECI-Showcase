//! Public Island Federation demo rules (see FEDERATION.md).
//! Synthetic data only; no private core access. The internal engine
//! uses SHA-256 receipts/commits; this dependency-free demo uses an
//! FNV-1a hash with the same shapes.

pub const QD_CELLS: [&str; 6] = ["verification", "coding", "commercial",
    "collective-intelligence", "memory", "autonomous-decision"];
pub const ADMISSION_MIN_ACCURACY: f64 = 0.8;

#[derive(Debug, Clone, PartialEq)]
pub struct IslandCard {
    pub island_id: String, pub owner: String, pub specialist: String,
    pub qd_cell: String, pub fingerprint: String,
    pub sandbox_default_deny: bool, pub synthetic_only: bool,
    pub constitution_ack: bool,
}

pub fn validate_card(card: &IslandCard) -> Result<(), &'static str> {
    let slug_ok = !card.island_id.is_empty() && card.island_id.len() <= 48
        && card.island_id.chars().all(|c| c.is_ascii_lowercase()
            || c.is_ascii_digit() || c == '-');
    if !slug_ok { return Err("island_id must be a lowercase slug"); }
    if card.owner.trim().is_empty() { return Err("owner required"); }
    if !QD_CELLS.contains(&card.qd_cell.as_str()) {
        return Err("unknown QD cell");
    }
    if card.fingerprint.trim().is_empty() {
        return Err("fingerprint required (anti-Sybil)");
    }
    if !card.sandbox_default_deny {
        return Err("sandbox default-deny egress required");
    }
    if !card.synthetic_only { return Err("synthetic-only data required"); }
    if !card.constitution_ack {
        return Err("constitution/founder-stop acknowledgement required");
    }
    Ok(())
}

/// Synthetic claim mission: confirm (1) or refute (0) a + b = claimed.
#[derive(Debug, Clone, PartialEq)]
pub struct Claim { pub a: i64, pub b: i64, pub claimed_sum: i64 }

pub fn mission_claims(seed: i64, n: usize) -> Vec<Claim> {
    (0..n).map(|i| {
        let i = i as i64;
        let a = (seed + i * 37) % 90 + 10;
        let b = (seed + i * 53) % 90 + 11;
        let false_claim = (seed + i * 29) % 7 < 3;
        Claim { a, b,
                claimed_sum: if false_claim { a + b + (i % 5) + 1 }
                             else { a + b } }
    }).collect()
}

/// Accept-all baseline: correct answers when confirming every claim.
pub fn baseline_correct(seed: i64, n: usize) -> usize {
    mission_claims(seed, n).iter()
        .filter(|c| c.claimed_sum == c.a + c.b).count()
}

pub fn score(seed: i64, answers: &[u8]) -> Result<usize, &'static str> {
    let claims = mission_claims(seed, answers.len());
    if answers.iter().any(|a| *a > 1) {
        return Err("answers must be 0 or 1");
    }
    Ok(claims.iter().zip(answers.iter()).filter(|(c, a)| {
        (**a == 1) == (c.claimed_sum == c.a + c.b)
    }).count())
}

/// Evolution round: winner stays, loser pruned only when strictly
/// below (tie prunes nobody), top two recombine only on a strict win.
pub fn evolution_round(scores: &[(String, f64)])
    -> Option<(String, Option<String>, Option<(String, String)>)> {
    if scores.len() < 2 { return None; }
    let mut ranked: Vec<&(String, f64)> = scores.iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let winner = ranked[0].0.clone();
    let loser = ranked[ranked.len() - 1];
    let prune = if loser.0 != winner && loser.1 < ranked[0].1 {
        Some(loser.0.clone())
    } else { None };
    let recombine = if ranked[0].1 > ranked[1].1 {
        Some((ranked[0].0.clone(), ranked[1].0.clone()))
    } else { None };
    Some((winner, prune, recombine))
}

/// Leaderboard from verified above-baseline results only; stars and
/// followers are not inputs and weigh 0.
pub fn leaderboard(results: &[(String, usize, bool)])
    -> Vec<(String, usize)> {
    let mut rows: Vec<(String, usize)> = Vec::new();
    for (island, correct, beats_baseline) in results {
        if !beats_baseline { continue; }
        match rows.iter_mut().find(|r| &r.0 == island) {
            Some(r) => r.1 += correct,
            None => rows.push((island.clone(), *correct)),
        }
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> IslandCard {
        IslandCard { island_id: "alpha-1".into(), owner: "Spec".into(),
            specialist: "verification".into(),
            qd_cell: "verification".into(), fingerprint: "fp-a".into(),
            sandbox_default_deny: true, synthetic_only: true,
            constitution_ack: true }
    }

    #[test]
    fn card_rules() {
        assert!(validate_card(&card()).is_ok());
        let mut bad = card(); bad.synthetic_only = false;
        assert!(validate_card(&bad).is_err());
        let mut bad = card(); bad.qd_cell = "nope".into();
        assert!(validate_card(&bad).is_err());
    }

    #[test]
    fn mission_baselines_match_published() {
        assert_eq!(baseline_correct(20261226, 20), 11);
        assert_eq!(baseline_correct(20261227, 20), 11);
        assert_eq!(baseline_correct(20261228, 20), 12);
        let perfect: Vec<u8> = mission_claims(20261226, 20).iter()
            .map(|c| if c.claimed_sum == c.a + c.b { 1 } else { 0 })
            .collect();
        assert_eq!(score(20261226, &perfect).unwrap(), 20);
        assert_eq!(score(20261226, &vec![1u8; 20]).unwrap(), 11);
    }

    #[test]
    fn evolution_tie_prunes_nobody() {
        let tie = vec![("a".to_string(), 0.9), ("b".to_string(), 0.9)];
        let (_, prune, recombine) = evolution_round(&tie).unwrap();
        assert_eq!(prune, None);
        assert_eq!(recombine, None);
        let spread = vec![("a".to_string(), 1.0), ("b".to_string(), 0.8),
                          ("c".to_string(), 0.5)];
        let (winner, prune, recombine) = evolution_round(&spread).unwrap();
        assert_eq!(winner, "a");
        assert_eq!(prune.as_deref(), Some("c"));
        assert_eq!(recombine, Some(("a".to_string(), "b".to_string())));
    }

    #[test]
    fn leaderboard_receipts_only() {
        let rows = leaderboard(&[("alpha-1".into(), 20, true),
                                 ("beta-1".into(), 11, false)]);
        assert_eq!(rows, vec![("alpha-1".to_string(), 20)]);
    }

    #[test]
    fn fuzz_invariants_300() {
        let mut s: u64 = 20261226;
        let mut next = move || { s = s.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407); (s >> 33) as i64 };
        for _ in 0..300 {
            let seed = next().abs() % 100000 + 1;
            assert!(baseline_correct(seed, 20) <= 20);
            let answers: Vec<u8> = (0..20)
                .map(|_| (next().abs() % 2) as u8).collect();
            assert!(score(seed, &answers).unwrap() <= 20);
        }
    }
}
