//! High-speed zero-dependency Rust Financial AI risk scoring & governance tier classifier for `kfair`.

use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskTier {
    Low,
    Medium,
    High,
    Critical,
}

pub fn score_and_classify(dims: &[f64; 6], weights: &[f64; 6]) -> (f64, RiskTier) {
    let mut num = 0.0;
    let mut den = 0.0;
    for i in 0..6 {
        num += dims[i].clamp(0.0, 100.0) * weights[i];
        den += weights[i];
    }
    let score = if den > 0.0 { (num / den).clamp(0.0, 100.0) } else { 0.0 };
    let tier = if score >= 75.0 {
        RiskTier::Critical
    } else if score >= 50.0 {
        RiskTier::High
    } else if score >= 25.0 {
        RiskTier::Medium
    } else {
        RiskTier::Low
    };
    (score, tier)
}

fn main() {
    let weights = [0.22, 0.18, 0.18, 0.16, 0.14, 0.12];
    let n = 5_000_000usize;
    let t0 = Instant::now();
    let mut counts = [0usize; 4];
    for i in 0..n {
        let base = (i % 101) as f64;
        let dims = [base, (base + 5.0).min(100.0), (base * 0.9), base, (base + 10.0).min(100.0), base * 0.8];
        let (_, tier) = score_and_classify(&dims, &weights);
        counts[tier as usize] += 1;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "kfair-rs: evaluated {n} AI governance risk profiles in {dt:.4}s ({:.1}M evals/s) | Low={} Med={} High={} Crit={}",
        (n as f64 / 1e6) / dt.max(1e-6),
        counts[0], counts[1], counts[2], counts[3]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_monotonic_tiers() {
        let w = [1.0; 6];
        assert_eq!(score_and_classify(&[0.0; 6], &w).1, RiskTier::Low);
        assert_eq!(score_and_classify(&[24.99; 6], &w).1, RiskTier::Low);
        assert_eq!(score_and_classify(&[25.0; 6], &w).1, RiskTier::Medium);
        assert_eq!(score_and_classify(&[49.99; 6], &w).1, RiskTier::Medium);
        assert_eq!(score_and_classify(&[50.0; 6], &w).1, RiskTier::High);
        assert_eq!(score_and_classify(&[74.99; 6], &w).1, RiskTier::High);
        assert_eq!(score_and_classify(&[75.0; 6], &w).1, RiskTier::Critical);
        assert_eq!(score_and_classify(&[100.0; 6], &w).1, RiskTier::Critical);
    }
}
